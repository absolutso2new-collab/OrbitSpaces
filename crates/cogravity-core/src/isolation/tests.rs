use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::fs_win::{ensure_junction, remove_tree_no_follow};
#[cfg(windows)]
use super::fs_win::wide_null;
use super::marketplace::{
    classify_junction_target_metadata, collect_sibling_shared_configs, parse_rfc3339_sort_key,
    prune_unshared_orphaned_marketplace_entries, reconcile_sanitized_gemini_config,
    reconcile_sanitized_gemini_config_with_sources, SectionSyncMode,
};
use super::*;

#[test]
fn merges_app_storage_writes_keyring_markers_and_heals_caches() {
    let base = std::env::temp_dir().join(format!("cogravity_iso_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);

    let space = SpaceConfig {
        id: "account-2".to_string(),
        name: "Account 2".to_string(),
        theme_id: "emerald".to_string(),
        share_skills_and_plugins: false,
        has_desktop_shortcut: false,
        last_healed_fingerprint: Some("old-fp".to_string()),
        created_at_epoch_s: 0,
    };

    let paths = space_paths(&base, &space.id);
    fs::create_dir_all(paths.user_data.join("GPUCache")).expect("create GPUCache");
    fs::write(
        paths.user_data.join("GPUCache").join("shader.bin"),
        vec![7u8; 1024],
    )
    .expect("write shader cache");
    fs::write(paths.user_data.join("SingletonLock"), "stale").expect("write stale lock");
    fs::write(
        paths.user_data.join("app_storage.json"),
        r#"{"agy.onboarding.lastLoginUsername":"alice@example.com"}"#,
    )
    .expect("write existing app_storage");

    let (_, updated) =
        prepare_space_for_launch(&base, &space, Some("new-fp"), false).expect("prepare");
    assert!(updated);
    assert!(!paths.user_data.join("SingletonLock").exists());
    assert!(!paths.user_data.join("GPUCache").exists());

    for marker in KEYRING_BYPASS_MARKERS {
        assert!(paths.home.join(".gemini").join("cache").join(marker).is_file());
        assert!(paths
            .home
            .join(".gemini")
            .join("antigravity")
            .join("cache")
            .join(marker)
            .is_file());
    }

    let raw = fs::read_to_string(paths.user_data.join("app_storage.json"))
        .expect("read app_storage");
    let parsed: Value = serde_json::from_str(&raw).expect("parse app_storage");
    assert_eq!(
        parsed["agy.onboarding.lastLoginUsername"],
        Value::String("alice@example.com".to_string())
    );
    assert_eq!(
        parsed["autoCheckForUpdates"],
        Value::String("false".to_string())
    );
    assert_eq!(
        parsed["runInBackground"],
        Value::String("false".to_string())
    );
    assert_eq!(
        parsed["hubSurfaceBackgroundColor"],
        Value::String("#071410".to_string())
    );

    fs::write(
        paths.user_data.join("app_storage.json"),
        r#"{"runInBackground":"true","agy.onboarding.lastLoginUsername":"alice@example.com"}"#,
    )
    .expect("override runInBackground");
    configure_app_storage(&paths.user_data, "#071410").expect("re-merge app_storage");
    let parsed2: Value = serde_json::from_str(
        &fs::read_to_string(paths.user_data.join("app_storage.json")).expect("read"),
    )
    .expect("parse");
    assert_eq!(parsed2["runInBackground"], Value::String("true".to_string()));

    remove_space_sandbox(&base, &space.id).expect("remove sandbox cleanly");
    assert!(!paths.root.exists());
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn seeds_sanitized_gemini_config_stripping_remote_and_billing_keys() {
    let base = std::env::temp_dir().join(format!("cogravity_cfg_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("create temp base");

    let src = base.join("host_config.json");
    let dst = base.join("space_config.json");
    fs::write(
        &src,
        r#"{
            "plugins": { "demo-plugin": { "enabled": true } },
            "sidecars": { "viewer": { "enabled": true } },
            "userSettings": {
                "permissionPreset": "Turbo",
                "enableTerminalSandbox": false,
                "orchestratorModel": "gemini-3",
                "remoteControlEnabled": true,
                "remoteControlHostname": "demo-workstation",
                "useAiCredits": true,
                "globalPermissionGrants": { "secret": true }
            },
            "internalAuth": "never-copy"
        }"#,
    )
    .expect("write host config");

    reconcile_sanitized_gemini_config(&src, &dst).expect("seed sanitized config");
    let seeded: Value =
        serde_json::from_str(&fs::read_to_string(&dst).expect("read dst")).expect("parse dst");
    assert_eq!(seeded["plugins"]["demo-plugin"]["enabled"], Value::Bool(true));
    assert_eq!(seeded["sidecars"]["viewer"]["enabled"], Value::Bool(true));
    assert_eq!(
        seeded["userSettings"]["permissionPreset"],
        Value::String("Turbo".to_string())
    );
    assert_eq!(
        seeded["userSettings"]["enableTerminalSandbox"],
        Value::Bool(false)
    );
    assert!(seeded["userSettings"].get("remoteControlEnabled").is_none());
    assert!(seeded["userSettings"].get("remoteControlHostname").is_none());
    assert!(seeded["userSettings"].get("useAiCredits").is_none());
    assert!(seeded["userSettings"].get("globalPermissionGrants").is_none());
    assert!(seeded.get("internalAuth").is_none());

    fs::write(
        &dst,
        r#"{
            "plugins": { "demo-plugin": { "enabled": false } },
            "userSettings": { "permissionPreset": "Default" }
        }"#,
    )
    .expect("customize space config");
    fs::write(
        &src,
        r#"{
            "plugins": { "demo-plugin": { "enabled": true }, "firebase": { "enabled": true } },
            "userSettings": { "permissionPreset": "Turbo" }
        }"#,
    )
    .expect("update host config");
    reconcile_sanitized_gemini_config(&src, &dst).expect("merge new plugins");
    let merged: Value = serde_json::from_str(&fs::read_to_string(&dst).expect("read merged"))
        .expect("parse merged");
    assert_eq!(merged["plugins"]["demo-plugin"]["enabled"], Value::Bool(false));
    assert_eq!(merged["plugins"]["firebase"]["enabled"], Value::Bool(true));
    assert_eq!(
        merged["userSettings"]["permissionPreset"],
        Value::String("Default".to_string())
    );
    let leftover_tmps: Vec<_> = fs::read_dir(&base)
        .expect("read_dir base")
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(leftover_tmps.is_empty(), "atomic config write must leave zero .tmp files");

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn reset_space_account_clears_auth_without_touching_theme_or_conversations() {
    let base = std::env::temp_dir().join(format!("cogravity_reset_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);

    let paths = space_paths(&base, "acct-2");
    let gemini = paths.home.join(".gemini");
    let ag_dir = gemini.join("antigravity");
    let cache_dir = gemini.join("cache");
    let convos = ag_dir.join("conversations");
    let network = paths.user_data.join("Network");
    fs::create_dir_all(&convos).expect("create convos");
    fs::create_dir_all(&cache_dir).expect("create cache");
    fs::create_dir_all(&network).expect("create network");

    fs::write(
        gemini.join("jetski-standalone-oauth-token"),
        r#"{"id_token_email":"a@b.com"}"#,
    )
    .expect("write root token");
    fs::write(
        ag_dir.join("antigravity-oauth-token"),
        r#"{"id_token_email":"a@b.com"}"#,
    )
    .expect("write antigravity token");
    fs::write(
        cache_dir.join("jetski-cli-oauth-token"),
        r#"{"id_token_email":"a@b.com"}"#,
    )
    .expect("write cache token");
    fs::write(gemini.join("google_accounts.json"), r#"{"active":"a@b.com"}"#)
        .expect("write accounts");
    fs::write(convos.join("chat-1.pb"), b"keep-me").expect("write convo");
    let cookies_path = network.join("Cookies");
    fs::write(&cookies_path, b"cookie-jar").expect("write cookies");
    let mut perms = fs::metadata(&cookies_path)
        .expect("cookies metadata")
        .permissions();
    perms.set_readonly(true);
    fs::set_permissions(&cookies_path, perms).expect("mark cookies readonly");
    fs::write(
        paths.user_data.join("app_storage.json"),
        r##"{"agy.onboarding.lastLoginUsername":"a@b.com","agy.onboarding.lastLoginIsGcpTos":"true","hubSurfaceBackgroundColor":"#0b0d1a"}"##,
    )
    .expect("write app_storage");

    reset_space_account(&base, "acct-2").expect("reset account");

    assert!(!gemini.join("jetski-standalone-oauth-token").exists());
    assert!(!ag_dir.join("antigravity-oauth-token").exists());
    assert!(!cache_dir.join("jetski-cli-oauth-token").exists());
    assert!(!gemini.join("google_accounts.json").exists());
    assert!(!network.join("Cookies").exists());
    assert!(convos.join("chat-1.pb").is_file());

    let parsed: Value = serde_json::from_str(
        &fs::read_to_string(paths.user_data.join("app_storage.json")).expect("read"),
    )
    .expect("parse");
    assert!(parsed.get("agy.onboarding.lastLoginUsername").is_none());
    assert!(parsed.get("agy.onboarding.lastLoginIsGcpTos").is_none());
    assert_eq!(
        parsed["hubSurfaceBackgroundColor"],
        Value::String("#0b0d1a".to_string())
    );

    let _ = fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn remove_space_sandbox_preserves_files_behind_managed_junctions() {
    let base = std::env::temp_dir().join(format!("cogravity_junc_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let spaces_root = base.join("spaces");
    let host_plugins = base.join("host-plugins");
    let host_cfg_skills = base.join("host-cfg-skills");
    let host_sidecars = base.join("host-sidecars");
    let host_ag_skills = base.join("host-ag-skills");
    fs::create_dir_all(&host_plugins).expect("create host plugins target");
    fs::create_dir_all(&host_cfg_skills).expect("create host cfg skills target");
    fs::create_dir_all(&host_sidecars).expect("create host sidecars target");
    fs::create_dir_all(&host_ag_skills).expect("create host ag skills target");

    let s_plugins = host_plugins.join("plugin-sentinel.txt");
    let s_cfg_skills = host_cfg_skills.join("cfg-skill-sentinel.txt");
    let s_sidecars = host_sidecars.join("sidecar-sentinel.txt");
    let s_skills = host_ag_skills.join("skill-sentinel.txt");
    fs::write(&s_plugins, "keep-plugins").expect("write plugin sentinel");
    fs::write(&s_cfg_skills, "keep-cfg-skills").expect("write cfg skill sentinel");
    fs::write(&s_sidecars, "keep-sidecars").expect("write sidecar sentinel");
    fs::write(&s_skills, "keep-skills").expect("write skill sentinel");

    let paths = space_paths(&spaces_root, "acct-junc");
    fs::create_dir_all(&paths.user_data).expect("create user-data");
    fs::create_dir_all(&paths.home).expect("create home");

    ensure_junction(
        &paths.home.join(".gemini").join("config").join("plugins"),
        &host_plugins,
    )
    .expect("link plugins");
    ensure_junction(
        &paths.home.join(".gemini").join("config").join("skills"),
        &host_cfg_skills,
    )
    .expect("link cfg skills");
    ensure_junction(
        &paths.home.join(".gemini").join("config").join("sidecars"),
        &host_sidecars,
    )
    .expect("link sidecars");
    ensure_junction(
        &paths.home.join(".gemini").join("antigravity").join("skills"),
        &host_ag_skills,
    )
    .expect("link ag skills");

    remove_space_sandbox(&spaces_root, "acct-junc").expect("delete sandbox safely");
    assert!(!paths.root.exists());
    assert_eq!(fs::read_to_string(&s_plugins).expect("read"), "keep-plugins");
    assert_eq!(
        fs::read_to_string(&s_cfg_skills).expect("read"),
        "keep-cfg-skills"
    );
    assert_eq!(fs::read_to_string(&s_sidecars).expect("read"), "keep-sidecars");
    assert_eq!(fs::read_to_string(&s_skills).expect("read"), "keep-skills");

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn rejects_path_traversal_space_ids_in_sandbox_operations() {
    let base = std::env::temp_dir().join(format!("cogravity_trav_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let spaces_root = base.join("spaces");
    let outside = base.join("outside");
    fs::create_dir_all(&spaces_root).expect("create spaces root");
    fs::create_dir_all(&outside).expect("create outside dir");
    let sentinel = outside.join("keep.txt");
    fs::write(&sentinel, "do-not-touch").expect("write outside sentinel");

    for bad_id in ["../outside", r"..\outside", "", "bad/id"] {
        let bad_space = SpaceConfig {
            id: bad_id.to_string(),
            name: "Bad".to_string(),
            theme_id: "emerald".to_string(),
            share_skills_and_plugins: false,
            has_desktop_shortcut: false,
            last_healed_fingerprint: None,
            created_at_epoch_s: 0,
        };
        assert!(
            matches!(
                prepare_space_for_launch(&spaces_root, &bad_space, None, false),
                Err(CoGravityError::InvalidSpaceId(_))
            ),
            "prepare_space_for_launch must reject '{bad_id}'"
        );
        assert!(
            matches!(
                repair_stopped_space(&spaces_root, bad_id),
                Err(CoGravityError::InvalidSpaceId(_))
            ),
            "repair_stopped_space must reject '{bad_id}'"
        );
        assert!(
            matches!(
                reset_space_account(&spaces_root, bad_id),
                Err(CoGravityError::InvalidSpaceId(_))
            ),
            "reset_space_account must reject '{bad_id}'"
        );
        assert!(
            matches!(
                remove_space_sandbox(&spaces_root, bad_id),
                Err(CoGravityError::InvalidSpaceId(_))
            ),
            "remove_space_sandbox must reject '{bad_id}'"
        );
    }

    assert_eq!(
        fs::read_to_string(&sentinel).expect("outside sentinel must survive"),
        "do-not-touch"
    );
    let _ = fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn remove_space_sandbox_deletes_deny_readdata_junctions_and_readonly_system_dirs() {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        SetFileAttributesW, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_READONLY,
        FILE_ATTRIBUTE_SYSTEM,
    };

    let base = std::env::temp_dir().join(format!("cogravity_ie5_{}", std::process::id()));
    let _ = remove_tree_no_follow(&base);
    let spaces_root = base.join("spaces");
    let host_keep = base.join("host-keep");
    fs::create_dir_all(&host_keep).expect("create host keep dir");
    let host_sentinel = host_keep.join("sentinel.txt");
    fs::write(&host_sentinel, "never-delete-host").expect("write host sentinel");

    let paths = space_paths(&spaces_root, "demo-space-repro");
    let ie_target = paths
        .home
        .join("AppData")
        .join("Local")
        .join("Microsoft")
        .join("Windows")
        .join("INetCache")
        .join("IE");
    let content_ie5 = paths
        .home
        .join("AppData")
        .join("Local")
        .join("Microsoft")
        .join("Windows")
        .join("INetCache")
        .join("Content.IE5");
    let start_menu_programs = paths
        .home
        .join("AppData")
        .join("Roaming")
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs");

    fs::create_dir_all(&paths.user_data).expect("create user-data");
    fs::create_dir_all(&ie_target).expect("create IE cache target");
    fs::create_dir_all(&start_menu_programs).expect("create Start Menu Programs");
    fs::write(ie_target.join("entry.dat"), b"cache").expect("write IE cache file");
    let desktop_ini = start_menu_programs.join("desktop.ini");
    let readonly_file = start_menu_programs.join("locked.txt");
    fs::write(&desktop_ini, "[.ShellClassInfo]\r\n").expect("write desktop.ini");
    fs::write(&readonly_file, "readonly").expect("write readonly file");

    ensure_junction(&paths.home.join("Desktop"), &host_keep).expect("link Desktop");

    ensure_junction(&content_ie5, &ie_target).expect("create Content.IE5 junction");
    let icacls_output = crate::hidden_command("icacls")
        .arg(&content_ie5)
        .args(["/deny", "*S-1-1-0:(RD)", "/L"])
        .output()
        .expect("run icacls deny ReadData");
    assert!(
        icacls_output.status.success(),
        "icacls must apply Deny ReadData ACL"
    );
    assert!(
        fs::read_dir(&content_ie5).is_err(),
        "Content.IE5 Deny ReadData ACL must block directory enumeration prior to deletion"
    );

    let start_menu_dir = start_menu_programs.parent().expect("Start Menu parent");
    unsafe {
        let _ = SetFileAttributesW(
            PCWSTR(wide_null(start_menu_dir).as_ptr()),
            FILE_ATTRIBUTE_READONLY,
        );
        let _ = SetFileAttributesW(
            PCWSTR(wide_null(&start_menu_programs).as_ptr()),
            FILE_ATTRIBUTE_READONLY,
        );
        let _ = SetFileAttributesW(
            PCWSTR(wide_null(&desktop_ini).as_ptr()),
            FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM,
        );
        let _ = SetFileAttributesW(
            PCWSTR(wide_null(&readonly_file).as_ptr()),
            FILE_ATTRIBUTE_READONLY,
        );
    }

    {
        use std::ffi::c_void;
        use std::mem::size_of;
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        use windows::Win32::Storage::FileSystem::{
            CreateFileW, FileBasicInfo, SetFileInformationByHandle, FILE_ATTRIBUTE_DIRECTORY,
            FILE_BASIC_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
            FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_WRITE_ATTRIBUTES,
            OPEN_EXISTING,
        };
        unsafe {
            if let Ok(handle) = CreateFileW(
                PCWSTR(wide_null(&content_ie5).as_ptr()),
                FILE_WRITE_ATTRIBUTES.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
                HANDLE::default(),
            ) {
                let basic = FILE_BASIC_INFO {
                    FileAttributes: (FILE_ATTRIBUTE_DIRECTORY
                        | FILE_ATTRIBUTE_HIDDEN
                        | FILE_ATTRIBUTE_SYSTEM)
                        .0,
                    ..Default::default()
                };
                let _ = SetFileInformationByHandle(
                    handle,
                    FileBasicInfo,
                    (&basic as *const FILE_BASIC_INFO).cast::<c_void>(),
                    size_of::<FILE_BASIC_INFO>() as u32,
                );
                let _ = CloseHandle(handle);
            }
        }
    }

    remove_space_sandbox(&spaces_root, "demo-space-repro")
        .expect("remove_space_sandbox must remove Content.IE5 Deny-ReadData & ReadOnly Start Menu");
    assert!(!paths.root.exists(), "sandbox root must be deleted");
    assert_eq!(
        fs::read_to_string(&host_sentinel).expect("host sentinel must survive"),
        "never-delete-host"
    );

    let _ = remove_tree_no_follow(&base);
}

#[cfg(windows)]
#[test]
fn sync_stopped_space_shared_skills_unlinks_junctions_immediately_and_ignores_uninitialized_home() {
    let base = std::env::temp_dir().join(format!(
        "cogravity_sync_skills_{}",
        std::process::id()
    ));
    let _ = remove_tree_no_follow(&base);
    let spaces_root = base.join("spaces");
    let host_skills = base.join("host_skills");
    fs::create_dir_all(&host_skills).expect("create host skills target");
    let host_sentinel = host_skills.join("keep.txt");
    fs::write(&host_sentinel, "host-skill-intact").expect("write host sentinel");

    let uninit_paths = space_paths(&spaces_root, "uninit-space");
    sync_stopped_space_shared_skills(&spaces_root, "uninit-space", false)
        .expect("uninitialized space sync must no-op");
    assert!(
        !uninit_paths.home.exists(),
        "sync must not prematurely create Space home directory"
    );

    let paths = space_paths(&spaces_root, "stopped-space");
    let link = paths.home.join(".gemini").join("skills");
    fs::create_dir_all(link.parent().expect(".gemini parent")).expect("create .gemini");
    ensure_junction(&link, &host_skills).expect("create .gemini/skills junction");
    assert!(
        fs::symlink_metadata(&link).is_ok(),
        "junction must exist before toggling off"
    );

    sync_stopped_space_shared_skills(&spaces_root, "stopped-space", false)
        .expect("sync off must unlink managed junctions");
    assert!(
        fs::symlink_metadata(&link).is_err(),
        "managed .gemini/skills junction must be removed immediately"
    );
    assert_eq!(
        fs::read_to_string(&host_sentinel).expect("host skill sentinel must survive"),
        "host-skill-intact"
    );

    let _ = remove_tree_no_follow(&base);
}

#[test]
fn unsharing_skills_prunes_pooled_marketplace_receipts_while_preserving_builtins_and_local_installs() {
    let base = std::env::temp_dir().join(format!("cogravity_unshare_{}", std::process::id()));
    let _ = remove_tree_no_follow(&base);
    let home = base.join("home");
    let cfg_dir = home.join(".gemini").join("config");
    let local_plugins = cfg_dir.join("plugins");
    fs::create_dir_all(local_plugins.join("local-only-plugin")).expect("create local plugin dir");

    let dst_cfg = cfg_dir.join("config.json");
    fs::write(
        &dst_cfg,
        r#"{
            "plugins": {
                "pooled-firecrawl": {
                    "enabled": true,
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/firecrawl",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "1.9.0"
                    }
                },
                "local-only-plugin": {
                    "enabled": true,
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/local",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "1.0.0"
                    }
                },
                "swarm": { "enabled": false }
            },
            "skills": {
                "pooled-skill": {
                    "installedFrom": {
                        "id": "antigravity-plugins-official/skill/web-perf",
                        "marketplace": "antigravity-plugins-official",
                        "version": "1.0.0"
                    }
                }
            },
            "userSettings": { "permissionPreset": "Turbo" }
        }"#,
    )
    .expect("write config.json");

    prune_unshared_orphaned_marketplace_entries(&home)
        .expect("prune unshared orphaned receipts");

    let parsed: Value =
        serde_json::from_str(&fs::read_to_string(&dst_cfg).expect("read cfg")).expect("parse");
    let plugins = parsed["plugins"].as_object().expect("plugins object");
    assert!(
        !plugins.contains_key("pooled-firecrawl"),
        "pooled Marketplace plugin absent from local folder must be pruned on unshare"
    );
    assert!(
        plugins.contains_key("local-only-plugin"),
        "genuinely local installed plugin directory must be preserved"
    );
    assert_eq!(
        plugins["swarm"]["enabled"],
        Value::Bool(false),
        "built-in non-installedFrom toggle must be preserved"
    );
    let skills = parsed["skills"].as_object().expect("skills object");
    assert!(
        !skills.contains_key("pooled-skill"),
        "pooled Marketplace skill with missing local skills dir must be pruned on unshare"
    );
    assert_eq!(
        parsed["userSettings"]["permissionPreset"],
        Value::String("Turbo".to_string())
    );

    let _ = remove_tree_no_follow(&base);
}

#[test]
fn backfills_and_upgrades_installed_from_while_preserving_space_toggles_and_mcp_isolation() {
    let base = std::env::temp_dir().join(format!("cogravity_prov_bf_{}", std::process::id()));
    let _ = remove_tree_no_follow(&base);
    let plugins_dir = base.join("shared_plugins");
    fs::create_dir_all(plugins_dir.join("firecrawl")).expect("create firecrawl dir");
    fs::write(
        plugins_dir.join("firecrawl").join("plugin.json"),
        r#"{"name":"firecrawl","version":"1.8.0"}"#,
    )
    .expect("write v1.8.0 manifest");

    let primary_cfg = base.join("primary_config.json");
    let dst_cfg = base.join("space_config.json");
    fs::write(
        &primary_cfg,
        r#"{
            "plugins": {
                "firecrawl": {
                    "enabled": true,
                    "installProvenance": { "installedAt": "2026-12-11T20:37:32.315063800Z" },
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/firecrawl",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "1.8.0"
                    },
                    "mcp": { "variables": { "PRIMARY_ONLY_SECRET": "do-not-leak" } }
                }
            }
        }"#,
    )
    .expect("write primary cfg");
    fs::write(
        &dst_cfg,
        r#"{
            "plugins": {
                "firecrawl": {
                    "enabled": false,
                    "mcp": { "variables": { "SPACE_LOCAL_VAR": "keep-me" } }
                }
            }
        }"#,
    )
    .expect("write space cfg without installedFrom");

    reconcile_sanitized_gemini_config_with_sources(
        &primary_cfg,
        &[],
        &[],
        SectionSyncMode::SharedDir(&plugins_dir),
        SectionSyncMode::LocalUnshared,
        &dst_cfg,
    )
    .expect("backfill installedFrom");

    let after_bf: Value =
        serde_json::from_str(&fs::read_to_string(&dst_cfg).expect("read dst")).expect("parse");
    let fc = &after_bf["plugins"]["firecrawl"];
    assert_eq!(fc["enabled"], Value::Bool(false));
    assert_eq!(
        fc["installedFrom"]["id"],
        Value::String("antigravity-plugins-partners/plugin/firecrawl".to_string())
    );
    assert_eq!(fc["installedFrom"]["version"], Value::String("1.8.0".to_string()));
    assert_eq!(
        fc["mcp"]["variables"]["SPACE_LOCAL_VAR"],
        Value::String("keep-me".to_string())
    );
    assert!(fc["mcp"]["variables"].get("PRIMARY_ONLY_SECRET").is_none());

    fs::write(
        plugins_dir.join("firecrawl").join("plugin.json"),
        r#"{"name":"firecrawl","version":"1.9.0"}"#,
    )
    .expect("write v1.9.0 manifest");
    fs::write(
        &primary_cfg,
        r#"{
            "plugins": {
                "firecrawl": {
                    "enabled": true,
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/firecrawl",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "1.9.0"
                    }
                }
            }
        }"#,
    )
    .expect("write upgraded primary cfg without installProvenance");

    reconcile_sanitized_gemini_config_with_sources(
        &primary_cfg,
        &[],
        &[],
        SectionSyncMode::SharedDir(&plugins_dir),
        SectionSyncMode::LocalUnshared,
        &dst_cfg,
    )
    .expect("upgrade installedFrom version");

    let after_up: Value =
        serde_json::from_str(&fs::read_to_string(&dst_cfg).expect("read upgraded"))
            .expect("parse");
    assert_eq!(after_up["plugins"]["firecrawl"]["enabled"], Value::Bool(false));
    assert_eq!(
        after_up["plugins"]["firecrawl"]["installedFrom"]["version"],
        Value::String("1.9.0".to_string())
    );
    assert!(
        after_up["plugins"]["firecrawl"].get("installProvenance").is_none(),
        "stale v1.8.0 installProvenance must be dropped when winning v1.9.0 receipt omits it"
    );
    assert_eq!(
        after_up["plugins"]["firecrawl"]["mcp"]["variables"]["SPACE_LOCAL_VAR"],
        Value::String("keep-me".to_string())
    );

    let _ = remove_tree_no_follow(&base);
}

#[test]
fn pools_sibling_space_provenance_and_keeps_primary_read_only() {
    let base = std::env::temp_dir().join(format!("cogravity_prov_sib_{}", std::process::id()));
    let _ = remove_tree_no_follow(&base);
    let plugins_dir = base.join("shared_plugins");
    fs::create_dir_all(plugins_dir.join("firecrawl")).expect("create firecrawl dir");
    fs::write(
        plugins_dir.join("firecrawl").join("plugin.json"),
        r#"{"name":"firecrawl","version":"1.8.0"}"#,
    )
    .expect("write manifest");

    let primary_cfg = base.join("primary_config.json");
    let primary_original = r#"{"plugins":{},"userSettings":{"permissionPreset":"Turbo"}}"#;
    fs::write(&primary_cfg, primary_original).expect("write primary cfg");

    let space_a_cfg = base.join("space_a_config.json");
    fs::write(
        &space_a_cfg,
        r#"{
            "plugins": {
                "firecrawl": {
                    "enabled": false,
                    "installProvenance": { "installedAt": "2026-12-11T20:37:32.315063800Z" },
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/firecrawl",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "1.8.0"
                    },
                    "mcp": { "variables": { "SIB_SECRET": "never-copy" } }
                }
            }
        }"#,
    )
    .expect("write space-a cfg");

    let space_b_cfg = base.join("space_b_config.json");
    reconcile_sanitized_gemini_config_with_sources(
        &primary_cfg,
        std::slice::from_ref(&space_a_cfg),
        &[],
        SectionSyncMode::SharedDir(&plugins_dir),
        SectionSyncMode::LocalUnshared,
        &space_b_cfg,
    )
    .expect("seed space-b with sibling provenance");

    let parsed_b: Value =
        serde_json::from_str(&fs::read_to_string(&space_b_cfg).expect("read space-b"))
            .expect("parse");
    let fc_b = &parsed_b["plugins"]["firecrawl"];
    assert_eq!(
        fc_b["installedFrom"]["id"],
        Value::String("antigravity-plugins-partners/plugin/firecrawl".to_string())
    );
    assert!(fc_b.get("enabled").is_none());
    assert!(fc_b.get("mcp").is_none());

    reconcile_sanitized_gemini_config_with_sources(
        &primary_cfg,
        &[space_b_cfg],
        &[],
        SectionSyncMode::SharedDir(&plugins_dir),
        SectionSyncMode::LocalUnshared,
        &space_a_cfg,
    )
    .expect("reconcile space-a");
    let parsed_a: Value =
        serde_json::from_str(&fs::read_to_string(&space_a_cfg).expect("read space-a"))
            .expect("parse");
    assert_eq!(
        parsed_a["plugins"]["firecrawl"]["installedFrom"]["version"],
        Value::String("1.8.0".to_string())
    );
    assert_eq!(
        fs::read_to_string(&primary_cfg).expect("read primary"),
        primary_original,
        "Primary config.json must stay strictly read-only"
    );

    let _ = remove_tree_no_follow(&base);
}

#[test]
fn prunes_uninstalled_marketplace_receipts_while_preserving_builtin_plugin_toggles() {
    let base = std::env::temp_dir().join(format!("cogravity_prov_prune_{}", std::process::id()));
    let _ = remove_tree_no_follow(&base);
    let plugins_dir = base.join("shared_plugins");
    fs::create_dir_all(&plugins_dir).expect("create empty shared plugins dir");

    let primary_cfg = base.join("primary_config.json");
    fs::write(
        &primary_cfg,
        r#"{
            "plugins": {
                "stale-marketplace": {
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/stale",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "1.0.0"
                    }
                },
                "swarm": { "enabled": false }
            }
        }"#,
    )
    .expect("write primary cfg");

    let dst_cfg = base.join("space_config.json");
    fs::write(
        &dst_cfg,
        r#"{
            "plugins": {
                "removed-plugin": {
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/removed",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "1.0.0"
                    }
                },
                "swarm": { "enabled": true }
            }
        }"#,
    )
    .expect("write space cfg");

    reconcile_sanitized_gemini_config_with_sources(
        &primary_cfg,
        &[],
        &[],
        SectionSyncMode::SharedDir(&plugins_dir),
        SectionSyncMode::LocalUnshared,
        &dst_cfg,
    )
    .expect("prune uninstalled marketplace entries");

    let parsed: Value =
        serde_json::from_str(&fs::read_to_string(&dst_cfg).expect("read dst")).expect("parse");
    let plugins = parsed["plugins"].as_object().expect("plugins object");
    assert!(!plugins.contains_key("removed-plugin"));
    assert!(!plugins.contains_key("stale-marketplace"));
    assert_eq!(plugins["swarm"]["enabled"], Value::Bool(true));

    fs::write(
        &dst_cfg,
        r#"{
            "plugins": {
                "dangling-plugin": {
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/dangling",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "1.0.0"
                    }
                },
                "swarm": { "enabled": true }
            }
        }"#,
    )
    .expect("write dangling space cfg");
    reconcile_sanitized_gemini_config_with_sources(
        &primary_cfg,
        &[],
        &[],
        SectionSyncMode::SharedTargetMissing,
        SectionSyncMode::SharedTargetMissing,
        &dst_cfg,
    )
    .expect("prune under confirmed missing shared target");
    let parsed_missing: Value =
        serde_json::from_str(&fs::read_to_string(&dst_cfg).expect("read dst")).expect("parse");
    let plugins_missing = parsed_missing["plugins"].as_object().expect("plugins");
    assert!(!plugins_missing.contains_key("dangling-plugin"));
    assert_eq!(plugins_missing["swarm"]["enabled"], Value::Bool(true));

    let _ = remove_tree_no_follow(&base);
}

#[test]
fn skips_marketplace_receipts_for_local_unshared_plugins_while_seeding_builtin_toggles() {
    let base = std::env::temp_dir().join(format!("cogravity_prov_local_{}", std::process::id()));
    let _ = remove_tree_no_follow(&base);
    fs::create_dir_all(&base).expect("create temp base");

    let primary_cfg = base.join("primary_config.json");
    fs::write(
        &primary_cfg,
        r#"{
            "plugins": {
                "firecrawl": {
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/firecrawl",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "1.9.0"
                    }
                },
                "swarm": { "enabled": false }
            }
        }"#,
    )
    .expect("write primary cfg");

    let dst_cfg = base.join("local_space_config.json");
    fs::write(
        &dst_cfg,
        r#"{
            "plugins": {
                "firecrawl": {
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/firecrawl",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "1.8.0"
                    }
                }
            }
        }"#,
    )
    .expect("write local space cfg");

    reconcile_sanitized_gemini_config_with_sources(
        &primary_cfg,
        &[],
        &[],
        SectionSyncMode::LocalUnshared,
        SectionSyncMode::LocalUnshared,
        &dst_cfg,
    )
    .expect("reconcile local unshared space");

    let parsed: Value =
        serde_json::from_str(&fs::read_to_string(&dst_cfg).expect("read dst")).expect("parse");
    let plugins = parsed["plugins"].as_object().expect("plugins");
    assert_eq!(
        plugins["firecrawl"]["installedFrom"]["version"],
        Value::String("1.8.0".to_string()),
        "Local unshared plugin directory must keep its own v1.8.0 receipt"
    );
    assert_eq!(
        plugins["swarm"]["enabled"],
        Value::Bool(false),
        "Built-in non-installedFrom toggle should still seed when missing"
    );

    let _ = remove_tree_no_follow(&base);
}

#[test]
fn sorts_rfc3339_fractional_nanoseconds_and_reconciles_skills_provenance() {
    assert!(
        parse_rfc3339_sort_key("2026-12-11T20:37:32.315063800Z")
            > parse_rfc3339_sort_key("2026-12-11T20:37:32Z")
    );
    assert!(
        parse_rfc3339_sort_key("2026-12-11T20:37:32.5Z")
            > parse_rfc3339_sort_key("2026-12-11T20:37:32.315Z")
    );

    let base =
        std::env::temp_dir().join(format!("cogravity_prov_skills_{}", std::process::id()));
    let _ = remove_tree_no_follow(&base);
    let skills_dir = base.join("shared_skills");
    fs::create_dir_all(skills_dir.join("web-perf")).expect("create web-perf skill dir");

    let primary_cfg = base.join("primary_config.json");
    fs::write(
        &primary_cfg,
        r#"{
            "skills": {
                "web-perf": {
                    "installProvenance": { "installedAt": "2026-12-11T20:37:32Z" },
                    "installedFrom": {
                        "id": "antigravity-plugins-official/skill/web-perf",
                        "marketplace": "antigravity-plugins-official",
                        "version": "1.0.0"
                    }
                }
            }
        }"#,
    )
    .expect("write primary cfg");

    let sib_cfg = base.join("sib_config.json");
    fs::write(
        &sib_cfg,
        r#"{
            "skills": {
                "web-perf": {
                    "installProvenance": { "installedAt": "2026-12-11T20:37:32.315063800Z" },
                    "installedFrom": {
                        "id": "antigravity-plugins-official/skill/web-perf",
                        "marketplace": "antigravity-plugins-official",
                        "version": "1.1.0"
                    }
                }
            }
        }"#,
    )
    .expect("write sibling cfg with newer fractional timestamp");

    let dst_cfg = base.join("space_config.json");
    fs::write(
        &dst_cfg,
        r#"{
            "skills": {
                "uninstalled-skill": {
                    "installedFrom": {
                        "id": "antigravity-plugins-official/skill/old",
                        "marketplace": "antigravity-plugins-official",
                        "version": "0.1.0"
                    }
                },
                "antigravity-plugins-official/skill/web-perf": {
                    "installDir": "web-perf",
                    "installedFrom": {
                        "id": "antigravity-plugins-official/skill/web-perf",
                        "marketplace": "antigravity-plugins-official",
                        "version": "1.1.0"
                    }
                }
            }
        }"#,
    )
    .expect("write dst cfg");

    reconcile_sanitized_gemini_config_with_sources(
        &primary_cfg,
        &[],
        &[sib_cfg],
        SectionSyncMode::LocalUnshared,
        SectionSyncMode::SharedDir(&skills_dir),
        &dst_cfg,
    )
    .expect("reconcile skills provenance");

    let parsed: Value =
        serde_json::from_str(&fs::read_to_string(&dst_cfg).expect("read dst")).expect("parse");
    let skills = parsed["skills"].as_object().expect("skills object");
    assert!(!skills.contains_key("uninstalled-skill"));
    assert!(
        skills.contains_key("antigravity-plugins-official/skill/web-perf"),
        "qualified skill key with valid installDir on disk must be preserved"
    );
    assert_eq!(
        skills["web-perf"]["installedFrom"]["version"],
        Value::String("1.1.0".to_string())
    );

    let _ = remove_tree_no_follow(&base);
}

#[cfg(windows)]
#[test]
fn sibling_donor_filter_requires_matching_junction_target() {
    let base =
        std::env::temp_dir().join(format!("cogravity_sib_target_{}", std::process::id()));
    let _ = remove_tree_no_follow(&base);
    let spaces_root = base.join("spaces");
    let host_plugins = base.join("host_plugins");
    let other_plugins = base.join("other_plugins");
    fs::create_dir_all(&host_plugins).expect("create host plugins");
    fs::create_dir_all(&other_plugins).expect("create other plugins");

    let plugins_rel = PathBuf::from(".gemini").join("config").join("plugins");

    let same_home = space_paths(&spaces_root, "sib-same").home;
    ensure_junction(&same_home.join(&plugins_rel), &host_plugins).expect("link same");
    let same_cfg = same_home.join(".gemini").join("config").join("config.json");
    fs::create_dir_all(same_cfg.parent().expect("parent")).expect("mkdir same cfg");
    fs::write(&same_cfg, r#"{"plugins":{}}"#).expect("write same cfg");

    let other_home = space_paths(&spaces_root, "sib-other").home;
    ensure_junction(&other_home.join(&plugins_rel), &other_plugins).expect("link other");
    let other_cfg = other_home.join(".gemini").join("config").join("config.json");
    fs::create_dir_all(other_cfg.parent().expect("parent")).expect("mkdir other cfg");
    fs::write(&other_cfg, r#"{"plugins":{}}"#).expect("write other cfg");

    let donors =
        collect_sibling_shared_configs(&spaces_root, "current-space", &plugins_rel, &host_plugins);
    assert_eq!(donors, vec![same_cfg]);

    let _ = remove_tree_no_follow(&base);
}

#[test]
fn transitions_install_dir_across_upgrade_without_losing_space_toggles_or_mcp() {
    let base =
        std::env::temp_dir().join(format!("cogravity_prov_idir_{}", std::process::id()));
    let _ = remove_tree_no_follow(&base);
    let plugins_dir = base.join("shared_plugins");
    let skills_dir = base.join("shared_skills");
    fs::create_dir_all(plugins_dir.join("new-firecrawl")).expect("create new-firecrawl");
    fs::write(
        plugins_dir.join("new-firecrawl").join("plugin.json"),
        r#"{"name":"firecrawl","version":"2.0.0"}"#,
    )
    .expect("write v2.0.0 manifest");
    fs::create_dir_all(skills_dir.join("new-skill-dir")).expect("create new-skill-dir");

    let primary_cfg = base.join("primary_config.json");
    fs::write(
        &primary_cfg,
        r#"{
            "plugins": {
                "firecrawl": {
                    "enabled": true,
                    "installDir": "new-firecrawl",
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/firecrawl",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "2.0.0"
                    },
                    "mcp": { "variables": { "PRIMARY_SECRET": "strip" } }
                }
            },
            "skills": {
                "custom-skill": {
                    "installDir": "new-skill-dir",
                    "installProvenance": { "installedAt": "2026-12-11T10:00:00Z" },
                    "installedFrom": {
                        "id": "antigravity-plugins-official/skill/custom",
                        "marketplace": "antigravity-plugins-official",
                        "version": "2.0.0"
                    }
                }
            }
        }"#,
    )
    .expect("write primary cfg");

    let dst_cfg = base.join("space_config.json");
    fs::write(
        &dst_cfg,
        r#"{
            "plugins": {
                "firecrawl": {
                    "enabled": false,
                    "installDir": "old-firecrawl",
                    "installProvenance": { "installedAt": "2026-12-12T23:59:59.999999999Z" },
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/firecrawl",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "1.0.0"
                    },
                    "mcp": { "variables": { "SPACE_TOKEN": "preserve-me" } }
                }
            },
            "skills": {
                "custom-skill": {
                    "installDir": "old-skill-dir",
                    "installProvenance": { "installedAt": "2026-12-12T23:59:59.999999999Z" },
                    "installedFrom": {
                        "id": "antigravity-plugins-official/skill/custom",
                        "marketplace": "antigravity-plugins-official",
                        "version": "1.0.0"
                    }
                }
            }
        }"#,
    )
    .expect("write dst cfg with stale old installDir");

    reconcile_sanitized_gemini_config_with_sources(
        &primary_cfg,
        &[],
        &[],
        SectionSyncMode::SharedDir(&plugins_dir),
        SectionSyncMode::SharedDir(&skills_dir),
        &dst_cfg,
    )
    .expect("reconcile installDir transition");

    let parsed: Value =
        serde_json::from_str(&fs::read_to_string(&dst_cfg).expect("read dst")).expect("parse");
    let fc = &parsed["plugins"]["firecrawl"];
    assert_eq!(fc["installDir"], Value::String("new-firecrawl".to_string()));
    assert_eq!(
        fc["installedFrom"]["version"],
        Value::String("2.0.0".to_string())
    );
    assert!(
        fc.get("installProvenance").is_none(),
        "stale installProvenance must be dropped on unit provenance update"
    );
    assert_eq!(fc["enabled"], Value::Bool(false));
    assert_eq!(
        fc["mcp"]["variables"]["SPACE_TOKEN"],
        Value::String("preserve-me".to_string())
    );
    assert!(fc["mcp"]["variables"].get("PRIMARY_SECRET").is_none());

    let sk = &parsed["skills"]["custom-skill"];
    assert_eq!(sk["installDir"], Value::String("new-skill-dir".to_string()));
    assert_eq!(
        sk["installedFrom"]["version"],
        Value::String("2.0.0".to_string())
    );

    let _ = remove_tree_no_follow(&base);
}

#[test]
fn preserves_space_provenance_when_shared_target_is_unreadable() {
    let dummy_target = Path::new("host-shared-plugins");
    assert_eq!(
        classify_junction_target_metadata(
            dummy_target,
            Err(std::io::Error::new(ErrorKind::PermissionDenied, "denied")),
        ),
        SectionSyncMode::SharedTargetUnreadable
    );
    assert_eq!(
        classify_junction_target_metadata(
            dummy_target,
            Err(std::io::Error::new(ErrorKind::NotFound, "missing")),
        ),
        SectionSyncMode::SharedTargetMissing
    );

    let base = std::env::temp_dir().join(format!(
        "cogravity_prov_unreadable_{}",
        std::process::id()
    ));
    let _ = remove_tree_no_follow(&base);
    fs::create_dir_all(&base).expect("create temp base");

    let primary_cfg = base.join("primary_config.json");
    fs::write(
        &primary_cfg,
        r#"{
            "plugins": {
                "firecrawl": {
                    "enabled": true,
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/firecrawl",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "2.0.0"
                    }
                },
                "extra-plugin": {
                    "installedFrom": {
                        "id": "antigravity-plugins-partners/plugin/extra",
                        "marketplace": "antigravity-plugins-partners",
                        "version": "1.0.0"
                    }
                },
                "swarm": { "enabled": false }
            }
        }"#,
    )
    .expect("write primary cfg");

    let dst_cfg = base.join("space_config.json");
    let original_dst = r#"{
  "plugins": {
    "firecrawl": {
      "enabled": false,
      "installedFrom": {
        "id": "antigravity-plugins-partners/plugin/firecrawl",
        "marketplace": "antigravity-plugins-partners",
        "version": "1.8.0"
      },
      "mcp": {
        "variables": {
          "SPACE_KEY": "keep"
        }
      }
    },
    "space-only": {
      "installedFrom": {
        "id": "antigravity-plugins-partners/plugin/space-only",
        "marketplace": "antigravity-plugins-partners",
        "version": "1.0.0"
      }
    }
  }
}"#;
    fs::write(&dst_cfg, original_dst).expect("write dst cfg");

    reconcile_sanitized_gemini_config_with_sources(
        &primary_cfg,
        &[],
        &[],
        SectionSyncMode::SharedTargetUnreadable,
        SectionSyncMode::SharedTargetUnreadable,
        &dst_cfg,
    )
    .expect("reconcile unreadable target must preserve dst");

    assert_eq!(
        fs::read_to_string(&dst_cfg).expect("read dst"),
        original_dst,
        "SharedTargetUnreadable must leave Space config.json untouched"
    );

    let _ = remove_tree_no_follow(&base);
}
