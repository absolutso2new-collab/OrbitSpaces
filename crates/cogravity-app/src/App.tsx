import { useEffect, useRef, useState, type FormEvent, type MouseEvent as ReactMouseEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { SpaceCard } from "./components/SpaceCard.tsx";
import { Toolbar } from "./components/Toolbar.tsx";
import {
  DeleteSpaceModal,
  SwitchAccountModal,
} from "./components/modals/ConfirmAccountModals.tsx";
import { GuideModal } from "./components/modals/GuideModal.tsx";
import { SettingsModal } from "./components/modals/SettingsModal.tsx";
import { SpaceEditorModal } from "./components/modals/SpaceEditorModal.tsx";
import { TermsModal } from "./components/modals/TermsModal.tsx";
import {
  APP_VERSION,
  CREATOR_LINKEDIN_URL,
  CURRENT_TERMS_VERSION,
  DEFAULT_THEMES,
  OFFICIAL_GITHUB_REPO_URL,
  isTauriRuntime,
  previewShortcutFileName,
} from "./constants.ts";
import { formatCommandError, isPartialSaveError } from "./errors.ts";
import {
  DEFAULT_UI_LANGUAGE,
  MESSAGES,
  TERMS_ACCEPTED_STORAGE_KEY,
  UI_LANGUAGE_STORAGE_KEY,
  normalizeUiLanguage,
  type UiLanguage,
} from "./i18n.ts";
import { BrandMark, IconGitHub, IconLinkedIn, IconPlus, IconSparkles } from "./icons.tsx";
import type { BusyAction, DashboardState, ProxyCheckReport, SpaceView } from "./types.ts";

function readPreviewAcceptedTermsVersion(): number {
  try {
    const raw = window.localStorage.getItem(TERMS_ACCEPTED_STORAGE_KEY);
    const parsed = raw ? Number.parseInt(raw, 10) : 0;
    return Number.isFinite(parsed) && parsed > 0 ? parsed : 0;
  } catch {
    return 0;
  }
}

export default function App() {
  const desktopBridge = isTauriRuntime();

  const [initialLoaded, setInitialLoaded] = useState(!desktopBridge);
  const [dashboard, setDashboard] = useState<DashboardState>(() => ({
    appVersion: APP_VERSION,
    portableMode: false,
    uiLanguage: DEFAULT_UI_LANGUAGE,
    termsAccepted: desktopBridge
      ? false
      : readPreviewAcceptedTermsVersion() >= CURRENT_TERMS_VERSION,
    termsVersion: CURRENT_TERMS_VERSION,
    creatorLinkedinUrl: CREATOR_LINKEDIN_URL,
    officialGithubUrl: OFFICIAL_GITHUB_REPO_URL,
    antigravityFound: false,
    antigravityPath: null,
    spacesRoot: "",
    globalProxy: { enabled: false, url: "" },
    mainAccount: { email: null, signedIn: false, running: false },
    themes: DEFAULT_THEMES,
    spaces: [],
    lastLaunchError: null,
  }));
  const [uiLanguage, setUiLanguage] = useState<UiLanguage>(() => {
    try {
      return normalizeUiLanguage(window.localStorage.getItem(UI_LANGUAGE_STORAGE_KEY));
    } catch {
      return DEFAULT_UI_LANGUAGE;
    }
  });
  const uiLanguageRef = useRef<UiLanguage>(uiLanguage);
  uiLanguageRef.current = uiLanguage;
  const langMutationSeqRef = useRef(0);
  const pendingLangSavesRef = useRef(0);
  const langSaveChainRef = useRef<Promise<void>>(Promise.resolve());
  const dashboardMutationSeqRef = useRef(0);
  const refreshReqSeqRef = useRef(0);
  const latestAppliedRefreshSeqRef = useRef(0);
  const backgroundPollInFlightRef = useRef(false);
  const lastLaunchErrorKeyRef = useRef<string | null>(null);
  const t = MESSAGES[uiLanguage];

  const [notice, setNotice] = useState<{ kind: "info" | "error"; text: string } | null>(null);
  const [modalError, setModalError] = useState<string | null>(null);
  const [busyAction, setBusyAction] = useState<BusyAction | null>(null);

  const [editorMode, setEditorMode] = useState<"create" | "edit" | null>(null);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [formName, setFormName] = useState("");
  const [formThemeId, setFormThemeId] = useState("indigo");
  const [formShortcut, setFormShortcut] = useState(true);
  const [formShareSkills, setFormShareSkills] = useState(true);

  const [deleteTargetId, setDeleteTargetId] = useState<string | null>(null);
  const [switchTargetId, setSwitchTargetId] = useState<string | null>(null);
  const [showSettings, setShowSettings] = useState(false);
  const [showGuide, setShowGuide] = useState(false);
  const [showTerms, setShowTerms] = useState(false);
  const [termsChecked, setTermsChecked] = useState(false);
  const [acceptingTerms, setAcceptingTerms] = useState(false);
  const [showOnboarding, setShowOnboarding] = useState(false);
  const [openMenuSpaceId, setOpenMenuSpaceId] = useState<string | null>(null);
  const [proxyReport, setProxyReport] = useState<ProxyCheckReport | null>(null);
  const [checkingProxy, setCheckingProxy] = useState(false);

  const termsGateRequired = initialLoaded && !dashboard.termsAccepted;
  const termsModalOpen = termsGateRequired || showTerms;
  const isBusy = busyAction !== null;

  const deleteTarget = deleteTargetId
    ? dashboard.spaces.find((s) => s.id === deleteTargetId) ?? null
    : null;
  const switchTarget = switchTargetId
    ? dashboard.spaces.find((s) => s.id === switchTargetId) ?? null
    : null;
  const editingSpace = editingId
    ? dashboard.spaces.find((s) => s.id === editingId) ?? null
    : null;

  const activeModalKey = termsGateRequired
    ? "terms:gate"
    : showTerms
      ? "terms:view"
      : editorMode
        ? `editor:${editorMode}:${editingId ?? "new"}`
        : switchTarget
          ? `switch:${switchTarget.id}`
          : deleteTarget
            ? `delete:${deleteTarget.id}`
            : showSettings
              ? "settings"
              : showGuide
                ? "guide"
                : null;

  const trimmedFormName = formName.trim();
  const candidateShortcutLower =
    trimmedFormName.length > 0 ? previewShortcutFileName(trimmedFormName).toLowerCase() : "";
  const duplicateNameConflict =
    trimmedFormName.length > 0 &&
    dashboard.spaces.some(
      (s) =>
        s.id !== editingId &&
        (s.name.trim().toLowerCase() === trimmedFormName.toLowerCase() ||
          s.shortcutName.toLowerCase() === candidateShortcutLower),
    );

  const creatorLinkedinUrl = dashboard.creatorLinkedinUrl || CREATOR_LINKEDIN_URL;
  const officialGithubUrl = dashboard.officialGithubUrl || OFFICIAL_GITHUB_REPO_URL;

  function bumpDashboardMutation() {
    dashboardMutationSeqRef.current += 1;
  }

  async function refresh(options?: { background?: boolean }) {
    if (!desktopBridge) return;
    const isBackground = Boolean(options?.background);
    if (isBackground) {
      if (document.visibilityState === "hidden" || backgroundPollInFlightRef.current) return;
      backgroundPollInFlightRef.current = true;
    }
    const reqSeq = ++refreshReqSeqRef.current;
    const mutSeqBefore = dashboardMutationSeqRef.current;
    const seqBefore = langMutationSeqRef.current;
    const hadPendingSave = pendingLangSavesRef.current > 0;
    try {
      const state = await invoke<DashboardState>("get_dashboard_state");
      if (
        mutSeqBefore !== dashboardMutationSeqRef.current ||
        reqSeq < latestAppliedRefreshSeqRef.current
      ) {
        return;
      }
      latestAppliedRefreshSeqRef.current = reqSeq;
      setDashboard(state);

      let activeLang = uiLanguageRef.current;
      if (
        !hadPendingSave &&
        pendingLangSavesRef.current === 0 &&
        langMutationSeqRef.current === seqBefore &&
        state.uiLanguage !== undefined
      ) {
        activeLang = normalizeUiLanguage(state.uiLanguage);
        if (activeLang !== uiLanguageRef.current) {
          uiLanguageRef.current = activeLang;
          setUiLanguage(activeLang);
        }
        try {
          window.localStorage.setItem(UI_LANGUAGE_STORAGE_KEY, activeLang);
        } catch {
          // Ignore storage access errors in restricted contexts.
        }
      }
      if (state.lastLaunchError) {
        const key = JSON.stringify(state.lastLaunchError);
        if (key !== lastLaunchErrorKeyRef.current) {
          lastLaunchErrorKeyRef.current = key;
          setNotice({
            kind: "error",
            text: formatCommandError(state.lastLaunchError, activeLang),
          });
        }
      }
    } catch (err) {
      if (
        mutSeqBefore === dashboardMutationSeqRef.current &&
        reqSeq >= latestAppliedRefreshSeqRef.current
      ) {
        const lang = uiLanguageRef.current;
        setNotice({
          kind: "error",
          text: MESSAGES[lang].noticeLoadFailed(formatCommandError(err, lang)),
        });
      }
    } finally {
      if (isBackground) {
        backgroundPollInFlightRef.current = false;
      }
      setInitialLoaded(true);
    }
  }

  function handleSelectLanguage(next: UiLanguage) {
    if (next === uiLanguageRef.current) return;
    langMutationSeqRef.current += 1;
    uiLanguageRef.current = next;
    setUiLanguage(next);
    try {
      window.localStorage.setItem(UI_LANGUAGE_STORAGE_KEY, next);
    } catch {
      // Ignore storage access errors in restricted contexts.
    }
    if (!desktopBridge) return;
    pendingLangSavesRef.current += 1;
    langSaveChainRef.current = langSaveChainRef.current.then(async () => {
      try {
        await invoke<string>("set_ui_language", { language: next });
      } catch (err) {
        const lang = uiLanguageRef.current;
        setNotice({
          kind: "error",
          text: MESSAGES[lang].noticeLanguageSaveFailed(formatCommandError(err, lang)),
        });
      } finally {
        pendingLangSavesRef.current = Math.max(0, pendingLangSavesRef.current - 1);
      }
    });
  }

  useEffect(() => {
    document.documentElement.lang = uiLanguage;
    document.title = t.documentTitle;
  }, [uiLanguage, t.documentTitle]);

  // Visibility-gated 3-second polling: pauses while minimized/hidden, refreshes immediately on focus.
  useEffect(() => {
    if (!desktopBridge) return;
    void refresh();
    const timer = window.setInterval(() => void refresh({ background: true }), 3000);
    const onVisible = () => {
      if (document.visibilityState === "visible") {
        void refresh({ background: true });
      }
    };
    const onFocus = () => void refresh({ background: true });
    document.addEventListener("visibilitychange", onVisible);
    window.addEventListener("focus", onFocus);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", onVisible);
      window.removeEventListener("focus", onFocus);
    };
  }, [desktopBridge]);

  useEffect(() => {
    if (!activeModalKey) return;
    const prevBodyOverflow = document.body.style.overflow;
    const prevHtmlOverflow = document.documentElement.style.overflow;
    document.body.style.overflow = "hidden";
    document.documentElement.style.overflow = "hidden";
    return () => {
      document.body.style.overflow = prevBodyOverflow;
      document.documentElement.style.overflow = prevHtmlOverflow;
    };
  }, [activeModalKey]);

  useEffect(() => {
    if (!notice || notice.kind !== "info") return;
    const timer = window.setTimeout(() => {
      setNotice((curr) => (curr === notice ? null : curr));
    }, 5500);
    return () => window.clearTimeout(timer);
  }, [notice]);

  useEffect(() => {
    if (!openMenuSpaceId) return;
    function onPointerDown(e: MouseEvent) {
      const target = e.target as HTMLElement | null;
      if (target && target.closest(".space-menu-wrap")) return;
      setOpenMenuSpaceId(null);
    }
    function onKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") {
        setOpenMenuSpaceId(null);
      }
    }
    document.addEventListener("mousedown", onPointerDown);
    window.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("mousedown", onPointerDown);
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [openMenuSpaceId]);

  useEffect(() => {
    if (!activeModalKey) return;
    function onKeyDown(e: KeyboardEvent) {
      if (e.key !== "Escape") return;
      if (termsGateRequired || isBusy || acceptingTerms) return;
      setEditorMode(null);
      setEditingId(null);
      setDeleteTargetId(null);
      setSwitchTargetId(null);
      setShowSettings(false);
      setShowGuide(false);
      setShowTerms(false);
      setModalError(null);
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [activeModalKey, isBusy, termsGateRequired, acceptingTerms]);

  const activeCount = dashboard.spaces.filter((s) => s.running).length;
  const hasSpaces = dashboard.spaces.length > 0;
  const onboardingVisible = !hasSpaces || showOnboarding;
  const themes = dashboard.themes.length > 0 ? dashboard.themes : DEFAULT_THEMES;

  useEffect(() => {
    if (dashboard.spaces.length === 0 && showOnboarding) {
      setShowOnboarding(false);
    }
  }, [dashboard.spaces.length, showOnboarding]);

  function nextDefaultSpaceName(): string {
    const existing = new Set(dashboard.spaces.map((s) => s.name.trim().toLowerCase()));
    let n = 2;
    while (existing.has(t.defaultSpaceName(n).toLowerCase()) || existing.has(`account ${n}`)) {
      n += 1;
    }
    return t.defaultSpaceName(n);
  }

  function openCreateModal() {
    setOpenMenuSpaceId(null);
    const palette = themes[dashboard.spaces.length % themes.length]?.id ?? "indigo";
    setModalError(null);
    setEditorMode("create");
    setEditingId(null);
    setFormName(nextDefaultSpaceName());
    setFormThemeId(palette);
    setFormShortcut(true);
    setFormShareSkills(true);
  }

  function openEditModal(space: SpaceView) {
    setOpenMenuSpaceId(null);
    setModalError(null);
    setEditorMode("edit");
    setEditingId(space.id);
    setFormName(space.name);
    setFormThemeId(space.themeId);
    setFormShortcut(space.hasDesktopShortcut);
    setFormShareSkills(space.shareSkillsAndPlugins);
  }

  function clearEditorModal() {
    setEditorMode(null);
    setEditingId(null);
    setModalError(null);
  }

  function dismissEditorModal() {
    if (isBusy) return;
    clearEditorModal();
  }

  function dismissSwitchModal() {
    if (isBusy) return;
    setSwitchTargetId(null);
    setModalError(null);
  }

  function dismissDeleteModal() {
    if (isBusy) return;
    setDeleteTargetId(null);
    setModalError(null);
  }

  function dismissSettingsModal() {
    if (isBusy) return;
    setShowSettings(false);
    setModalError(null);
  }

  function dismissGuideModal() {
    if (isBusy) return;
    setShowGuide(false);
    setModalError(null);
  }

  function dismissTermsModal() {
    if (termsGateRequired || acceptingTerms) return;
    setShowTerms(false);
    setModalError(null);
  }

  function openTermsViewer() {
    setOpenMenuSpaceId(null);
    setModalError(null);
    setShowSettings(false);
    setShowGuide(false);
    setShowTerms(true);
  }

  async function handleAcceptTerms() {
    if (!termsChecked || acceptingTerms) return;
    setAcceptingTerms(true);
    setModalError(null);
    try {
      if (!desktopBridge) {
        try {
          window.localStorage.setItem(
            TERMS_ACCEPTED_STORAGE_KEY,
            String(dashboard.termsVersion || CURRENT_TERMS_VERSION),
          );
        } catch {
          // Ignore storage errors in restricted contexts.
        }
        setDashboard((prev) => ({ ...prev, termsAccepted: true }));
        setShowTerms(false);
        setTermsChecked(false);
        setNotice({ kind: "info", text: MESSAGES[uiLanguageRef.current].noticeTermsAccepted });
        return;
      }

      const nextState = await invoke<DashboardState>("accept_terms");
      bumpDashboardMutation();
      setDashboard(nextState);
      setShowTerms(false);
      setTermsChecked(false);
      setNotice({ kind: "info", text: MESSAGES[uiLanguageRef.current].noticeTermsAccepted });
    } catch (err) {
      const lang = uiLanguageRef.current;
      setModalError(MESSAGES[lang].noticeTermsSaveFailed(formatCommandError(err, lang)));
    } finally {
      setAcceptingTerms(false);
    }
  }

  async function handleDeclineTerms() {
    if (acceptingTerms) return;
    if (!desktopBridge) {
      setModalError(MESSAGES[uiLanguageRef.current].noticeDeclinePreview);
      return;
    }
    try {
      await invoke("exit_app");
    } catch {
      window.close();
    }
  }

  async function submitSpace(launchNow: boolean) {
    if (!trimmedFormName || duplicateNameConflict || isBusy) return;

    if (!desktopBridge) {
      setNotice({ kind: "error", text: t.noticePreviewCannotCreate });
      clearEditorModal();
      return;
    }

    setBusyAction({
      id: editingId ?? "__create__",
      kind: editorMode === "create" ? (launchNow ? "create-launch" : "create-only") : "save",
    });
    setNotice(null);
    setModalError(null);
    try {
      if (editorMode === "create") {
        const created = await invoke<SpaceView>("create_space", {
          input: {
            name: trimmedFormName,
            themeId: formThemeId,
            shareSkillsAndPlugins: formShareSkills,
            createShortcut: formShortcut,
            launchNow,
          },
        });
        setShowOnboarding(false);
        const activeMessages = MESSAGES[uiLanguageRef.current];
        setNotice({
          kind: "info",
          text: launchNow
            ? activeMessages.noticeCreatedAndLaunched(created.name)
            : activeMessages.noticeCreatedOnly(created.name, created.hasDesktopShortcut),
        });
      } else if (editorMode === "edit" && editingId) {
        const updated = await invoke<SpaceView>("update_space_config", {
          input: {
            id: editingId,
            name: trimmedFormName,
            themeId: formThemeId,
            shareSkillsAndPlugins: formShareSkills,
            createShortcut: formShortcut,
          },
        });
        setNotice({
          kind: "info",
          text: MESSAGES[uiLanguageRef.current].noticeSavedChanges(updated.name),
        });
      }
      clearEditorModal();
      bumpDashboardMutation();
      await refresh();
    } catch (err) {
      const text = formatCommandError(err, uiLanguageRef.current);
      if (isPartialSaveError(err)) {
        clearEditorModal();
        setNotice({ kind: "error", text });
        bumpDashboardMutation();
        await refresh();
      } else {
        setModalError(text);
      }
    } finally {
      setBusyAction(null);
    }
  }

  async function handleFormSubmit(e: FormEvent) {
    e.preventDefault();
    await submitSpace(editorMode === "create");
  }

  async function handleLaunch(space: SpaceView) {
    setOpenMenuSpaceId(null);
    if (!desktopBridge) {
      setNotice({ kind: "error", text: t.noticePreviewCannotLaunch });
      return;
    }
    setBusyAction({ id: space.id, kind: "launch" });
    setNotice(null);
    try {
      await invoke<number>("launch_space", { id: space.id });
      const activeMessages = MESSAGES[uiLanguageRef.current];
      setNotice({
        kind: "info",
        text: space.account.signedIn
          ? activeMessages.noticeOpenedSignedIn(space.name, space.account.email)
          : activeMessages.noticeOpenedFirstSignIn(space.name),
      });
      bumpDashboardMutation();
      await refresh();
    } catch (err) {
      setNotice({
        kind: "error",
        text: formatCommandError(err, uiLanguageRef.current),
      });
    } finally {
      setBusyAction(null);
    }
  }

  async function handleFocus(space: SpaceView) {
    setOpenMenuSpaceId(null);
    if (!desktopBridge) return;
    setBusyAction({ id: space.id, kind: "focus" });
    try {
      await invoke("focus_space", { id: space.id });
    } catch (err) {
      setNotice({
        kind: "error",
        text: formatCommandError(err, uiLanguageRef.current),
      });
    } finally {
      setBusyAction(null);
    }
  }

  async function handleStop(space: SpaceView) {
    setOpenMenuSpaceId(null);
    if (!desktopBridge) return;
    setBusyAction({ id: space.id, kind: "stop" });
    setNotice(null);
    try {
      await invoke("stop_space", { id: space.id });
      setNotice({
        kind: "info",
        text: MESSAGES[uiLanguageRef.current].noticeClosedSpace(space.name),
      });
    } catch (err) {
      setNotice({
        kind: "error",
        text: formatCommandError(err, uiLanguageRef.current),
      });
    } finally {
      bumpDashboardMutation();
      await refresh();
      setBusyAction(null);
    }
  }

  async function handleToggleShortcut(space: SpaceView) {
    setOpenMenuSpaceId(null);
    if (!desktopBridge) return;
    setBusyAction({ id: space.id, kind: "shortcut" });
    setNotice(null);
    try {
      const enabled = await invoke<boolean>("toggle_space_shortcut", {
        id: space.id,
        enabled: !space.hasDesktopShortcut,
      });
      const activeMessages = MESSAGES[uiLanguageRef.current];
      setNotice({
        kind: "info",
        text: enabled
          ? activeMessages.noticeShortcutAdded(space.shortcutName)
          : activeMessages.noticeShortcutRemoved(space.name),
      });
      bumpDashboardMutation();
      await refresh();
    } catch (err) {
      setNotice({
        kind: "error",
        text: formatCommandError(err, uiLanguageRef.current),
      });
    } finally {
      setBusyAction(null);
    }
  }

  async function handleRepair(space: SpaceView) {
    setOpenMenuSpaceId(null);
    if (!desktopBridge) return;
    setBusyAction({ id: space.id, kind: "repair" });
    setNotice(null);
    try {
      const freed = await invoke<number>("repair_space", { id: space.id });
      const mb = (freed / (1024 * 1024)).toFixed(1);
      setNotice({
        kind: "info",
        text: MESSAGES[uiLanguageRef.current].noticeRepairedSpace(space.name, mb),
      });
      bumpDashboardMutation();
      await refresh();
    } catch (err) {
      setNotice({
        kind: "error",
        text: formatCommandError(err, uiLanguageRef.current),
      });
    } finally {
      setBusyAction(null);
    }
  }

  async function handleConfirmSwitchAccount(closeFirst: boolean) {
    if (!switchTarget || !desktopBridge || isBusy) return;
    const target = switchTarget;
    const targetId = target.id;
    setBusyAction({ id: targetId, kind: closeFirst ? "close-switch" : "switch" });
    setNotice(null);
    setModalError(null);
    try {
      if (closeFirst) {
        await invoke("stop_space", { id: targetId });
      }
      await invoke<SpaceView>("reset_space_account", { id: targetId });
      setSwitchTargetId((curr) => (curr === targetId ? null : curr));
      setNotice({
        kind: "info",
        text: MESSAGES[uiLanguageRef.current].noticeSignedOutSpace(target.name),
      });
      bumpDashboardMutation();
      await refresh();
    } catch (err) {
      setModalError(formatCommandError(err, uiLanguageRef.current));
      bumpDashboardMutation();
      await refresh();
    } finally {
      setBusyAction(null);
    }
  }

  async function handleConfirmDelete(closeFirst: boolean) {
    if (!deleteTarget || !desktopBridge || isBusy) return;
    const target = deleteTarget;
    const targetId = target.id;
    setBusyAction({ id: targetId, kind: closeFirst ? "close-delete" : "delete" });
    setNotice(null);
    setModalError(null);
    try {
      if (closeFirst) {
        await invoke("stop_space", { id: targetId });
      }
      await invoke("delete_space", { id: targetId });
      setDeleteTargetId((curr) => (curr === targetId ? null : curr));
      setNotice({
        kind: "info",
        text: MESSAGES[uiLanguageRef.current].noticeRemovedSpace(target.name),
      });
      bumpDashboardMutation();
      await refresh();
    } catch (err) {
      setModalError(formatCommandError(err, uiLanguageRef.current));
      bumpDashboardMutation();
      await refresh();
    } finally {
      setBusyAction(null);
    }
  }

  async function handleLocateAntigravity() {
    if (!desktopBridge) {
      const msg = t.noticeFilePickerDesktopOnly;
      if (showSettings) {
        setModalError(msg);
      } else {
        setNotice({ kind: "error", text: msg });
      }
      return;
    }
    try {
      const selected = await open({
        directory: false,
        multiple: false,
        filters: [{ name: "Antigravity 2.0", extensions: ["exe"] }],
      });
      if (typeof selected !== "string") return;
      const state = await invoke<DashboardState>("set_antigravity_path", { path: selected });
      bumpDashboardMutation();
      setDashboard(state);
      setModalError(null);
      setNotice({
        kind: "info",
        text: MESSAGES[uiLanguageRef.current].noticeConnectedAntigravity(selected),
      });
    } catch (err) {
      const text = formatCommandError(err, uiLanguageRef.current);
      if (isPartialSaveError(err)) {
        bumpDashboardMutation();
        await refresh();
      }
      if (showSettings) {
        setModalError(text);
      } else {
        setNotice({ kind: "error", text });
      }
    }
  }

  async function handleOpenManagedFolder(spaceId: string | null) {
    setOpenMenuSpaceId(null);
    if (!desktopBridge) {
      const msg = t.noticeOpenFolderPreviewOnly;
      if (showSettings) {
        setModalError(msg);
      } else {
        setNotice({ kind: "error", text: msg });
      }
      return;
    }
    try {
      await invoke("open_managed_folder", { spaceId });
    } catch (err) {
      const text = formatCommandError(err, uiLanguageRef.current);
      if (showSettings) {
        setModalError(text);
      } else {
        setNotice({ kind: "error", text });
      }
    }
  }

  async function handleSaveProxy(enabled: boolean, url: string) {
    if (!desktopBridge) return;
    try {
      const state = await invoke<DashboardState>("set_global_proxy", { enabled, url });
      bumpDashboardMutation();
      setDashboard(state);
      setProxyReport(null);
      setModalError(null);
      setNotice({
        kind: "info",
        text: MESSAGES[uiLanguageRef.current].noticeProxySaved(enabled),
      });
    } catch (err) {
      setModalError(formatCommandError(err, uiLanguageRef.current));
    }
  }

  async function handleCheckProxy() {
    if (!desktopBridge) return;
    setCheckingProxy(true);
    setModalError(null);
    try {
      const report = await invoke<ProxyCheckReport>("check_proxy");
      setProxyReport(report);
    } catch (err) {
      setModalError(formatCommandError(err, uiLanguageRef.current));
    } finally {
      setCheckingProxy(false);
    }
  }

  async function handleCopySpacesRoot() {
    if (!dashboard.spacesRoot) return;
    try {
      await navigator.clipboard.writeText(dashboard.spacesRoot);
      setNotice({ kind: "info", text: t.noticeCopiedPath });
    } catch {
      setModalError(t.noticeCopyFailed);
    }
  }

  async function handleOpenCreatorLinkedin(e: ReactMouseEvent<HTMLAnchorElement>) {
    e.preventDefault();
    if (desktopBridge) {
      try {
        await invoke("open_creator_linkedin");
      } catch (err) {
        const lang = uiLanguageRef.current;
        const text = MESSAGES[lang].noticeOpenLinkedinFailed(formatCommandError(err, lang));
        if (showGuide || showSettings) {
          setModalError(text);
        } else {
          setNotice({ kind: "error", text });
        }
      }
      return;
    }
    window.open(creatorLinkedinUrl, "_blank", "noopener,noreferrer");
  }

  async function handleOpenOfficialGithub(e: ReactMouseEvent<HTMLAnchorElement>) {
    e.preventDefault();
    if (desktopBridge) {
      try {
        await invoke("open_official_github");
      } catch (err) {
        const lang = uiLanguageRef.current;
        const text = MESSAGES[lang].noticeOpenGithubFailed(formatCommandError(err, lang));
        if (showGuide || showSettings || termsModalOpen) {
          setModalError(text);
        } else {
          setNotice({ kind: "error", text });
        }
      }
      return;
    }
    window.open(officialGithubUrl, "_blank", "noopener,noreferrer");
  }

  return (
    <div className="app-shell">
      {!initialLoaded && (
        <div className="boot-skeleton">
          <div className="app-toolbar">
            <div className="toolbar-inner">
              <div className="toolbar-brand">
                <BrandMark />
                <h1>CoGravity</h1>
              </div>
              <span className="status-chip">{t.bootLoadingLabel}</span>
            </div>
          </div>
          <div className="main-stage">
            <div className="surface-card skeleton-bar" />
            <div className="surface-card skeleton-panel" />
          </div>
        </div>
      )}

      {initialLoaded && dashboard.termsAccepted && (
        <>
          <Toolbar
            desktopBridge={desktopBridge}
            portableMode={dashboard.portableMode}
            antigravityFound={dashboard.antigravityFound}
            antigravityPath={dashboard.antigravityPath}
            activeCount={activeCount}
            uiLanguage={uiLanguage}
            isBusy={isBusy}
            t={t}
            onSelectLanguage={handleSelectLanguage}
            onLocateAntigravity={() => void handleLocateAntigravity()}
            onOpenSettings={() => {
              setOpenMenuSpaceId(null);
              setModalError(null);
              setShowSettings(true);
            }}
            onOpenGuide={() => {
              setOpenMenuSpaceId(null);
              setModalError(null);
              setShowGuide(true);
            }}
            onOpenCreate={openCreateModal}
          />

          <main className="main-stage">
            {!desktopBridge && (
              <div className="inline-banner info">
                <span>
                  {t.previewBannerBeforeCode}
                  <code>OrbitSpaces.exe</code>
                  {t.previewBannerAfterCode}
                </span>
              </div>
            )}

            <section className="surface-card primary-card" aria-label={t.primarySectionAria}>
              <div className="primary-identity">
                <span
                  className={
                    dashboard.mainAccount.running ? "status-dot ready" : "status-dot muted"
                  }
                />
                <div className="primary-copy">
                  <div className="primary-title-row">
                    <span className="primary-title">{t.primaryTitle}</span>
                    {dashboard.mainAccount.email ? (
                      <span className="primary-email" title={dashboard.mainAccount.email}>
                        {dashboard.mainAccount.email}
                      </span>
                    ) : dashboard.mainAccount.signedIn ? (
                      <span className="primary-email">{t.primarySignedIn}</span>
                    ) : null}
                  </div>
                  <p className="primary-note">{t.primaryNote}</p>
                </div>
              </div>

              <span
                className={
                  dashboard.mainAccount.running ? "state-pill live" : "state-pill idle"
                }
              >
                {dashboard.mainAccount.running ? t.primaryStateActive : t.primaryStateMain}
              </span>
            </section>

            {onboardingVisible && (
              <section
                id="welcome-guide-panel"
                className={
                  hasSpaces
                    ? "surface-card onboarding-panel compact"
                    : "surface-card onboarding-panel"
                }
                aria-label={t.welcomeSectionAria}
              >
                <div className="onboarding-head">
                  <div className="onboarding-copy">
                    <h2>{t.welcomeHeadline}</h2>
                    <p>{t.welcomeSubtitle}</p>
                  </div>
                  {hasSpaces && (
                    <button
                      type="button"
                      className="btn-ghost"
                      onClick={() => setShowOnboarding(false)}
                    >
                      {t.hideWelcomeGuide}
                    </button>
                  )}
                </div>

                <div className="steps-strip">
                  <div className="step-col">
                    <div className="step-head">
                      <span className="step-badge">1</span>
                      <h3>{t.step1Title}</h3>
                    </div>
                    <p>{t.step1Body}</p>
                  </div>
                  <div className="step-col">
                    <div className="step-head">
                      <span className="step-badge">2</span>
                      <h3>{t.step2Title}</h3>
                    </div>
                    <p>{t.step2Body}</p>
                  </div>
                  <div className="step-col">
                    <div className="step-head">
                      <span className="step-badge">3</span>
                      <h3>{t.step3Title}</h3>
                    </div>
                    <p>{t.step3Body}</p>
                  </div>
                </div>

                {!hasSpaces && (
                  <div className="onboarding-actions">
                    <button
                      type="button"
                      className="btn-primary btn-lg"
                      onClick={openCreateModal}
                      disabled={isBusy}
                    >
                      <IconPlus />
                      <span>{t.createFirstSpaceCta}</span>
                    </button>
                    <button
                      type="button"
                      className="btn-secondary"
                      onClick={() => {
                        setModalError(null);
                        setShowGuide(true);
                      }}
                    >
                      {t.howIsolationWorks}
                    </button>
                  </div>
                )}
              </section>
            )}

            {hasSpaces && (
              <section className="spaces-section">
                <div className="section-head">
                  <div>
                    <h2>{t.spacesHeading}</h2>
                    <p className="section-hint">{t.spacesHint}</p>
                  </div>
                  <button
                    type="button"
                    className={showOnboarding ? "toolbar-btn active" : "toolbar-btn"}
                    onClick={() => setShowOnboarding((prev) => !prev)}
                  >
                    <IconSparkles />
                    <span>{showOnboarding ? t.hideWelcomeGuide : t.welcomeGuidePill}</span>
                  </button>
                </div>

                <div className="spaces-grid">
                  {dashboard.spaces.map((space) => (
                    <SpaceCard
                      key={space.id}
                      space={space}
                      spaceBusy={busyAction?.id === space.id ? busyAction.kind : null}
                      isBusy={isBusy}
                      menuOpen={openMenuSpaceId === space.id}
                      t={t}
                      onToggleMenu={() =>
                        setOpenMenuSpaceId((curr) => (curr === space.id ? null : space.id))
                      }
                      onLaunch={(s) => void handleLaunch(s)}
                      onFocus={(s) => void handleFocus(s)}
                      onStop={(s) => void handleStop(s)}
                      onEdit={openEditModal}
                      onToggleShortcut={(s) => void handleToggleShortcut(s)}
                      onOpenFolder={(id) => void handleOpenManagedFolder(id)}
                      onRequestSwitchAccount={(id) => {
                        setOpenMenuSpaceId(null);
                        setModalError(null);
                        setSwitchTargetId(id);
                      }}
                      onRepair={(s) => void handleRepair(s)}
                      onRequestDelete={(id) => {
                        setOpenMenuSpaceId(null);
                        setModalError(null);
                        setDeleteTargetId(id);
                      }}
                    />
                  ))}
                </div>
              </section>
            )}
          </main>

          <footer className="app-legal-footer" aria-label={t.footerAriaLabel}>
            <div className="footer-inner">
              <div className="footer-left">
                <a
                  href={creatorLinkedinUrl}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="creator-credit-pill"
                  aria-label={t.creatorCreditAria}
                  title={creatorLinkedinUrl}
                  onClick={(e) => void handleOpenCreatorLinkedin(e)}
                  onAuxClick={(e) => {
                    if (e.button === 1) void handleOpenCreatorLinkedin(e);
                  }}
                >
                  <IconLinkedIn />
                  <span>{t.creatorFullCredit}</span>
                  <span className="credit-arrow" aria-hidden="true">
                    ↗
                  </span>
                </a>
                <span className="footer-disclaimer-copy">{t.footerDisclaimerText}</span>
              </div>
              <div className="footer-right">
                <a
                  href={officialGithubUrl}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="btn-ghost legal-link github-footer-link"
                  aria-label={t.officialGithubAria}
                  title={officialGithubUrl}
                  onClick={(e) => void handleOpenOfficialGithub(e)}
                  onAuxClick={(e) => {
                    if (e.button === 1) void handleOpenOfficialGithub(e);
                  }}
                >
                  <IconGitHub />
                  <span>{t.officialGithubLink}</span>
                  <span className="credit-arrow" aria-hidden="true">
                    ↗
                  </span>
                </a>
                <button
                  type="button"
                  className="btn-ghost legal-link"
                  onClick={openTermsViewer}
                >
                  {t.viewTermsButton}
                </button>
              </div>
            </div>
          </footer>
        </>
      )}

      {notice && !termsGateRequired && (
        <div className="toast-viewport">
          <div className={`toast-card ${notice.kind}`}>
            <span>{notice.text}</span>
            <button
              type="button"
              className="toast-close"
              onClick={() => setNotice(null)}
              aria-label={t.dismissNoticeAria}
            >
              ×
            </button>
          </div>
        </div>
      )}

      {editorMode && (
        <SpaceEditorModal
          editorMode={editorMode}
          editingRunning={Boolean(editingSpace?.running)}
          formName={formName}
          formThemeId={formThemeId}
          formShortcut={formShortcut}
          formShareSkills={formShareSkills}
          trimmedFormName={trimmedFormName}
          duplicateNameConflict={duplicateNameConflict}
          themes={themes}
          modalError={modalError}
          busyAction={busyAction}
          isBusy={isBusy}
          t={t}
          onChangeName={(name) => {
            setFormName(name);
            if (modalError) setModalError(null);
          }}
          onChangeThemeId={setFormThemeId}
          onChangeShortcut={setFormShortcut}
          onChangeShareSkills={setFormShareSkills}
          onSubmitForm={(e) => void handleFormSubmit(e)}
          onCreateOnly={() => void submitSpace(false)}
          onDismiss={dismissEditorModal}
        />
      )}

      {switchTarget && (
        <SwitchAccountModal
          target={switchTarget}
          modalError={modalError}
          busyAction={busyAction}
          isBusy={isBusy}
          t={t}
          onConfirm={(closeFirst) => void handleConfirmSwitchAccount(closeFirst)}
          onDismiss={dismissSwitchModal}
        />
      )}

      {deleteTarget && (
        <DeleteSpaceModal
          target={deleteTarget}
          modalError={modalError}
          busyAction={busyAction}
          isBusy={isBusy}
          t={t}
          onConfirm={(closeFirst) => void handleConfirmDelete(closeFirst)}
          onDismiss={dismissDeleteModal}
        />
      )}

      {showSettings && (
        <SettingsModal
          uiLanguage={uiLanguage}
          portableMode={dashboard.portableMode}
          antigravityPath={dashboard.antigravityPath}
          spacesRoot={dashboard.spacesRoot}
          globalProxy={dashboard.globalProxy}
          proxyReport={proxyReport}
          checkingProxy={checkingProxy}
          termsVersion={dashboard.termsVersion}
          modalError={modalError}
          isBusy={isBusy}
          t={t}
          onSelectLanguage={handleSelectLanguage}
          onSaveProxy={(enabled, url) => void handleSaveProxy(enabled, url)}
          onCheckProxy={() => void handleCheckProxy()}
          onLocateAntigravity={() => void handleLocateAntigravity()}
          onOpenSpacesRoot={() => void handleOpenManagedFolder(null)}
          onCopySpacesRoot={() => void handleCopySpacesRoot()}
          onOpenTerms={openTermsViewer}
          onDismiss={dismissSettingsModal}
        />
      )}

      {showGuide && (
        <GuideModal
          appVersion={dashboard.appVersion}
          creatorLinkedinUrl={creatorLinkedinUrl}
          officialGithubUrl={officialGithubUrl}
          hasSpaces={hasSpaces}
          modalError={modalError}
          isBusy={isBusy}
          t={t}
          onOpenOfficialGithub={(e) => void handleOpenOfficialGithub(e)}
          onOpenCreatorLinkedin={(e) => void handleOpenCreatorLinkedin(e)}
          onShowWelcomeGuide={() => {
            dismissGuideModal();
            setShowOnboarding(true);
          }}
          onDismiss={dismissGuideModal}
        />
      )}

      {termsModalOpen && (
        <TermsModal
          termsGateRequired={termsGateRequired}
          termsVersion={dashboard.termsVersion}
          officialGithubUrl={officialGithubUrl}
          uiLanguage={uiLanguage}
          termsChecked={termsChecked}
          acceptingTerms={acceptingTerms}
          gateErrorNotice={notice?.kind === "error" ? notice.text : null}
          modalError={modalError}
          t={t}
          onSelectLanguage={handleSelectLanguage}
          onChangeTermsChecked={(checked) => {
            setTermsChecked(checked);
            if (modalError) setModalError(null);
          }}
          onOpenOfficialGithub={(e) => void handleOpenOfficialGithub(e)}
          onDecline={() => void handleDeclineTerms()}
          onAccept={() => void handleAcceptTerms()}
          onDismiss={dismissTermsModal}
        />
      )}
    </div>
  );
}

