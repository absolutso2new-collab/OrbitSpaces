/**
 * Trilingual UI localization dictionary for OrbitSpaces (`en` default, `zh-TW`, `zh-CN`).
 *
 * Strictly typed via `Record<UiLanguage, UiMessages>` so TypeScript rejects any
 * missing key across locales at build time without external i18n dependencies.
 */

import { OFFICIAL_GITHUB_DISPLAY } from "./constants.ts";

export type UiLanguage = "en" | "zh-TW" | "zh-CN";

export const DEFAULT_UI_LANGUAGE: UiLanguage = "en";
export const UI_LANGUAGE_STORAGE_KEY = "OrbitSpaces.uiLanguage";
export const TERMS_ACCEPTED_STORAGE_KEY = "OrbitSpaces.acceptedTermsVersion";

export interface LanguageOption {
  code: UiLanguage;
  shortLabel: string;
  ariaLabel: string;
}

export const LANGUAGE_OPTIONS: ReadonlyArray<LanguageOption> = [
  { code: "en", shortLabel: "EN", ariaLabel: "English" },
  { code: "zh-TW", shortLabel: "繁", ariaLabel: "繁體中文 (Traditional Chinese)" },
  { code: "zh-CN", shortLabel: "简", ariaLabel: "简体中文 (Simplified Chinese)" },
];

/** Normalizes any stored language code to a supported locale, defaulting strictly to `"en"`. */
export function normalizeUiLanguage(raw: string | null | undefined): UiLanguage {
  if (!raw) return DEFAULT_UI_LANGUAGE;
  const cleaned = raw.trim().toLowerCase().replace(/_/g, "-");
  if (
    cleaned === "zh-tw" ||
    cleaned === "zh-hant" ||
    cleaned === "zh-hk" ||
    cleaned === "zh-mo"
  ) {
    return "zh-TW";
  }
  if (cleaned === "zh-cn" || cleaned === "zh-hans" || cleaned === "zh-sg") {
    return "zh-CN";
  }
  return DEFAULT_UI_LANGUAGE;
}

export interface CommandErrorMessages {
  termsAcceptanceRequired: string;
  emptySpaceName: string;
  duplicateSpaceName: string;
  invalidSpaceId: (detail: string) => string;
  spaceNotFound: (id: string) => string;
  spaceNotRunning: string;
  spaceRunningBeforeRepair: string;
  spaceRunningBeforeSwitchAccount: string;
  spaceRunningBeforeDelete: string;
  windowFocusFailed: string;
  stopAccessDenied: (pid: number) => string;
  stopTimedOut: (pid: number) => string;
  antigravityNotFound: (detail: string) => string;
  invalidAntigravityExecutable: (path: string) => string;
  folderNotFound: (path: string) => string;
  createdButShortcutFailed: (name: string, detail: string) => string;
  createdButLaunchFailed: (name: string, detail: string) => string;
  updatedButShortcutFailed: (name: string, detail: string) => string;
  antigravityPathSavedButShortcutFailed: (name: string, detail: string) => string;
  shortcutFailed: (detail: string) => string;
  processFailed: (detail: string) => string;
  ioFailed: (detail: string) => string;
  jsonFailed: (detail: string) => string;
  taskJoinFailed: (detail: string) => string;
}

export interface UiMessages {
  documentTitle: string;
  navAriaLabel: string;
  portableBadge: string;
  creatorFullCredit: string;
  creatorCreditAria: string;
  followLinkedinAction: string;
  metaLinkedinAria: string;
  officialGithubLink: string;
  officialGithubAria: string;
  verifyOnGithubAction: string;
  metaSourceLabel: string;
  metaSourceValue: string;
  officialSourceSecurityNote: string;
  footerAriaLabel: string;
  statusActiveSpaces: (count: number) => string;
  statusReady: string;
  statusLocateAntigravity: string;
  statusBrowserPreview: string;
  languageSwitcherLabel: string;
  settingsButtonLabel: string;
  helpButtonLabel: string;
  helpButtonTitle: string;
  newSpaceButton: string;
  bootLoadingLabel: string;
  previewBannerBeforeCode: string;
  previewBannerAfterCode: string;
  dismissNoticeAria: string;
  primarySectionAria: string;
  primaryTitle: string;
  primarySignedIn: string;
  primaryNote: string;
  primaryStateActive: string;
  primaryStateMain: string;
  welcomeSectionAria: string;
  welcomeHeadline: string;
  welcomeSubtitle: string;
  hideWelcomeGuide: string;
  showWelcomeGuide: string;
  welcomeGuidePill: string;
  step1Title: string;
  step1Body: string;
  step2Title: string;
  step2Body: string;
  step3Title: string;
  step3Body: string;
  createFirstSpaceCta: string;
  howIsolationWorks: string;
  spacesHeading: string;
  spacesHint: string;
  accountSignedInGeneric: string;
  accountSignInAgainTag: string;
  accountFirstLaunchPlaceholder: string;
  spaceRunningState: (ramMb: number | null) => string;
  spaceReadyState: string;
  duplicateQuotaPrefix: string;
  duplicateQuotaSuffix: string;
  switchAccountButton: string;
  shortcutActivePill: string;
  noShortcutPill: string;
  skillsSharedPill: string;
  isolatedPluginsPill: string;
  bringToFront: string;
  closeWindow: string;
  launchAntigravity: string;
  moreActionsLabel: string;
  menuEditSpace: string;
  menuAddShortcut: string;
  menuRemoveShortcut: string;
  menuOpenSpaceFolder: string;
  menuSwitchAccount: string;
  menuClearCache: string;
  menuClearCacheRunning: string;
  menuDeleteSpace: string;
  busyLaunching: string;
  busyFocusing: string;
  busyClosing: string;
  busyCreating: string;
  busySaving: string;
  busyCleaning: string;
  busySigningOut: string;
  busyDeleting: string;
  busyClosingAndSigningOut: string;
  busyClosingAndDeleting: string;
  closeModalAria: string;
  createModalTitle: string;
  editModalTitle: string;
  spaceNameLabel: string;
  spaceNamePlaceholder: string;
  defaultSpaceName: (n: number) => string;
  duplicateSpaceNameError: string;
  editRunningSpaceHint: string;
  windowTintLabel: string;
  themeLabels: Record<string, string>;
  toggleShortcutTitle: string;
  toggleShortcutDesc: string;
  toggleSkillsTitle: string;
  toggleSkillsDesc: string;
  cancelButton: string;
  createOnlyButton: string;
  createAndLaunchButton: string;
  saveChangesButton: string;
  switchModalTitle: (name: string) => string;
  switchModalRunningNote: string;
  switchModalBodyBeforeName: (email: string | null) => string;
  switchModalBodyAfterName: string;
  signOutSpaceButton: string;
  closeAndSignOutButton: string;
  deleteModalTitle: (name: string) => string;
  deleteModalRunningNote: string;
  deleteModalBody: string;
  deleteSpaceButton: string;
  closeAndDeleteButton: string;
  settingsModalTitle: string;
  settingsLanguageLabel: string;
  settingsOpenFolderButton: string;
  settingsCopyPathButton: string;
  settingsLegalLabel: string;
  settingsProxyLabel: string;
  settingsProxyEnableLabel: string;
  settingsProxyPlaceholder: string;
  settingsProxySaveButton: string;
  settingsProxyCheckButton: string;
  settingsProxyCheckingLabel: string;
  noticeProxySaved: (enabled: boolean) => string;
  guideModalTitle: string;
  guideItem1Title: string;
  guideItem1Body: string;
  guideItem2Title: string;
  guideItem2Body: string;
  guideItem3Title: string;
  guideItem3Body: string;
  metaVersionLabel: string;
  metaModeLabel: string;
  metaModePortable: string;
  metaModeInstalled: string;
  metaAntigravityLabel: string;
  metaNotDetectedYet: string;
  metaChangeButton: string;
  metaSpacesFolderLabel: string;
  metaCreatorLabel: string;
  metaCreatorValue: string;
  gotItButton: string;
  noticeLoadFailed: (err: string) => string;
  noticePreviewCannotCreate: string;
  noticeCreatedAndLaunched: (name: string) => string;
  noticeCreatedOnly: (name: string, hasShortcut: boolean) => string;
  noticeSavedChanges: (name: string) => string;
  noticePreviewCannotLaunch: string;
  noticeOpenedSignedIn: (name: string, email: string | null) => string;
  noticeOpenedFirstSignIn: (name: string) => string;
  noticeClosedSpace: (name: string) => string;
  noticeShortcutAdded: (shortcutName: string) => string;
  noticeShortcutRemoved: (name: string) => string;
  noticeRepairedSpace: (name: string, mb: string) => string;
  noticeSignedOutSpace: (name: string) => string;
  noticeRemovedSpace: (name: string) => string;
  noticeFilePickerDesktopOnly: string;
  noticeConnectedAntigravity: (path: string) => string;
  noticeLanguageSaveFailed: (err: string) => string;
  noticeOpenLinkedinFailed: (err: string) => string;
  noticeOpenGithubFailed: (err: string) => string;
  noticeCopiedPath: string;
  noticeCopyFailed: string;
  noticeOpenFolderPreviewOnly: string;
  termsAcceptedPill: (version: number) => string;
  termsTitle: string;
  termsIntro: string;
  termsIntroAccepted: string;
  termsSummaryTitle: string;
  termsSummaryBullets: [string, string, string, string, string];
  termsFullClausesHeading: string;
  termsSection1Title: string;
  termsSection1Body: string;
  termsSection2Title: string;
  termsSection2Body: string;
  termsSection3Title: string;
  termsSection3Body: string;
  termsSection4Title: string;
  termsSection4Body: string;
  termsAgreeCheckboxLabel: string;
  termsDeclineExitButton: string;
  termsAgreeContinueButton: string;
  termsCloseButton: string;
  viewTermsButton: string;
  footerDisclaimerText: string;
  noticeTermsAccepted: string;
  noticeTermsSaveFailed: (err: string) => string;
  noticeDeclinePreview: string;
  errors: CommandErrorMessages;
}

export const MESSAGES: Record<UiLanguage, UiMessages> = {
  en: {
    documentTitle: "OrbitSpaces | Parallel Spaces for Antigravity 2.0",
    navAriaLabel: "OrbitSpaces navigation",
    portableBadge: "Portable",
    creatorFullCredit: "OrbitSpaces by Keith Li - Follow me on LinkedIn",
    creatorCreditAria: "OrbitSpaces by Keith Li - Follow me on LinkedIn (opens in browser)",
    followLinkedinAction: "Follow on LinkedIn",
    metaLinkedinAria: "Follow on LinkedIn: Keith Li (opens in browser)",
    officialGithubLink: "Official GitHub",
    officialGithubAria:
      "Open official OrbitSpaces GitHub repository in browser (verify official downloads)",
    verifyOnGithubAction: "Verify on GitHub",
    metaSourceLabel: "Official Source",
    metaSourceValue: OFFICIAL_GITHUB_DISPLAY,
    officialSourceSecurityNote:
      "Security tip: Only download OrbitSpaces from official GitHub Releases (with SHA-256 checksums) to avoid modified or malware-injected copies.",
    footerAriaLabel: "Creator credit, official source, and legal disclaimer",
    statusActiveSpaces: (count) => `${count} Space${count === 1 ? "" : "s"} Active`,
    statusReady: "Antigravity 2.0 Ready",
    statusLocateAntigravity: "Locate Antigravity 2.0",
    statusBrowserPreview: "Browser Preview",
    languageSwitcherLabel: "UI Language",
    settingsButtonLabel: "Settings",
    helpButtonLabel: "Help",
    helpButtonTitle: "How OrbitSpaces Works & About",
    newSpaceButton: "New Space",
    bootLoadingLabel: "Loading OrbitSpaces Spaces…",
    previewBannerBeforeCode: "Preview Mode: Launch ",
    previewBannerAfterCode:
      " on Windows to create live Antigravity 2.0 Spaces and Desktop shortcuts.",
    dismissNoticeAria: "Dismiss notice",
    primarySectionAria: "Primary Antigravity 2.0 Account",
    primaryTitle: "Primary Antigravity 2.0",
    primarySignedIn: "Signed in",
    primaryNote:
      "Untouched by OrbitSpaces: keep opening your main account via your normal Antigravity icon.",
    primaryStateActive: "Active",
    primaryStateMain: "Main Account",
    welcomeSectionAria: "Welcome Guide",
    welcomeHeadline: "Run multiple Antigravity 2.0 accounts side-by-side.",
    welcomeSubtitle:
      "Give each authorized Google account its own Space, color-badged Desktop shortcut, and separate projects, with 0 MB background RAM once launched.",
    hideWelcomeGuide: "Hide Guide",
    showWelcomeGuide: "Show Welcome Guide",
    welcomeGuidePill: "Quick Guide",
    step1Title: "Create a Space",
    step1Body: "Pick a friendly name and subtle window tint so each open app looks distinct.",
    step2Title: "Sign In Once",
    step2Body: "Log into another Google account natively inside the new Antigravity 2.0 window.",
    step3Title: "Launch Anytime",
    step3Body:
      "Double-click your Desktop or Start Menu shortcut directly; OrbitSpaces stays out of your way.",
    createFirstSpaceCta: "Create Your First Space",
    howIsolationWorks: "How It Works",
    spacesHeading: "Account Spaces",
    spacesHint: "Closing OrbitSpaces leaves all running Antigravity 2.0 windows open.",
    accountSignedInGeneric: "Signed in with Google",
    accountSignInAgainTag: "Sign in again",
    accountFirstLaunchPlaceholder: "Sign in with Google on first launch",
    spaceRunningState: (ramMb) => `Running${ramMb !== null ? ` · ${ramMb} MB` : ""}`,
    spaceReadyState: "Ready",
    duplicateQuotaPrefix: "Same Google account as ",
    duplicateQuotaSuffix: ": quota is shared.",
    switchAccountButton: "Switch Account",
    shortcutActivePill: "Desktop & Start Shortcut",
    noShortcutPill: "No Desktop Shortcut",
    skillsSharedPill: "Skills Shared",
    isolatedPluginsPill: "Isolated Plugins",
    bringToFront: "Bring to Front",
    closeWindow: "Close Window",
    launchAntigravity: "Launch Antigravity",
    moreActionsLabel: "More",
    menuEditSpace: "Edit Space…",
    menuAddShortcut: "Add Desktop Shortcut",
    menuRemoveShortcut: "Remove Desktop Shortcut",
    menuOpenSpaceFolder: "Open Space Folder",
    menuSwitchAccount: "Switch Google Account…",
    menuClearCache: "Clear Cache & Locks",
    menuClearCacheRunning: "Clear Cache & Locks (close first)",
    menuDeleteSpace: "Delete Space…",
    busyLaunching: "Launching…",
    busyFocusing: "Switching…",
    busyClosing: "Closing…",
    busyCreating: "Creating…",
    busySaving: "Saving…",
    busyCleaning: "Cleaning…",
    busySigningOut: "Signing out…",
    busyDeleting: "Deleting…",
    busyClosingAndSigningOut: "Closing & signing out…",
    busyClosingAndDeleting: "Closing & deleting…",
    closeModalAria: "Close modal",
    createModalTitle: "Create a New Space",
    editModalTitle: "Edit Space",
    spaceNameLabel: "Space Name",
    spaceNamePlaceholder: "e.g. Account 2, Side Project, Client App",
    defaultSpaceName: (n) => `Account ${n}`,
    duplicateSpaceNameError: "Another Space already uses this name or shortcut filename.",
    editRunningSpaceHint:
      "Window tint and shared skills/plugins changes take effect the next time this Space launches.",
    windowTintLabel: "Window Tint & Shortcut Badge",
    themeLabels: {
      indigo: "Nebula Indigo",
      emerald: "Aurora Emerald",
      amber: "Solar Amber",
      rose: "Nova Rose",
      cyan: "Glacier Cyan",
      obsidian: "Pure Obsidian",
    },
    toggleShortcutTitle: "Add color-badged shortcut to Desktop & Start Menu",
    toggleShortcutDesc:
      "Distinct badged icon matching this Space's tint; double-click anytime with zero background app.",
    toggleSkillsTitle: "Share my installed skills, plugins & presets",
    toggleSkillsDesc:
      "Reuses your main Antigravity 2.0 skills, plugins, and permission presets safely while keeping Google logins, projects, and chats 100% separate.",
    cancelButton: "Cancel",
    createOnlyButton: "Create Only",
    createAndLaunchButton: "Create & Launch",
    saveChangesButton: "Save Changes",
    switchModalTitle: (name) => `Sign out “${name}”?`,
    switchModalRunningNote:
      "This Space is currently open. Clicking “Close Window & Sign Out” will close its Antigravity 2.0 window first, then clear the saved Google sign-in.",
    switchModalBodyBeforeName: (email) =>
      `This clears only the saved Google sign-in session${email ? ` (${email})` : ""} inside `,
    switchModalBodyAfterName:
      " so you can log into another Google account on next launch. Your projects, chat history, theme tint, and Desktop shortcut stay untouched.",
    signOutSpaceButton: "Sign Out Space",
    closeAndSignOutButton: "Close Window & Sign Out",
    deleteModalTitle: (name) => `Delete “${name}”?`,
    deleteModalRunningNote:
      "This Space is currently open. Clicking “Close Window & Delete” will close its Antigravity 2.0 window first, then remove the Space.",
    deleteModalBody:
      "This removes the Space's isolated Google sign-in session, chat history, and Desktop/Start Menu shortcuts. Your actual project folders, Desktop files, and installed host plugins are never deleted.",
    deleteSpaceButton: "Delete Space",
    closeAndDeleteButton: "Close Window & Delete",
    settingsModalTitle: "Settings",
    settingsLanguageLabel: "Interface Language",
    settingsOpenFolderButton: "Open Folder",
    settingsCopyPathButton: "Copy Path",
    settingsLegalLabel: "Terms & Legal",
    settingsProxyLabel: "Global Proxy",
    settingsProxyEnableLabel: "Enable",
    settingsProxyPlaceholder: "http://user:pass@host:port",
    settingsProxySaveButton: "Save",
    settingsProxyCheckButton: "Check",
    settingsProxyCheckingLabel: "Checking...",
    noticeProxySaved: (enabled) =>
      enabled
        ? "Global proxy saved. Restart open Spaces to apply."
        : "Global proxy disabled. Restart open Spaces to apply.",
    guideModalTitle: "How OrbitSpaces Works",
    guideItem1Title: "100% Separate Google Accounts",
    guideItem1Body:
      "Each Space runs inside its own private folder so separate Google accounts never overwrite each other's login, while your Primary Antigravity 2.0 installation stays completely untouched.",
    guideItem2Title: "Color-Badged Desktop Shortcuts (0 MB Idle RAM)",
    guideItem2Body:
      "Every Space gets a color-badged Desktop and Start Menu shortcut matching its window tint. Double-clicking opens that Antigravity 2.0 window directly and exits OrbitSpaces immediately.",
    guideItem3Title: "Shared Skills & Clean Updates",
    guideItem3Body:
      "Spaces can safely reuse your installed skills, plugins, and permission presets while keeping projects and chats isolated, and automatically clear stale caches after Antigravity updates. Clicking Restart to Update only closes that window at first while other open Spaces stay visible for ~10s before Google's updater force-kills them via Stop-Process to overwrite Antigravity.exe: finish active agent turns and manually close open Spaces before updating in Primary.",
    metaVersionLabel: "Version",
    metaModeLabel: "Run Mode",
    metaModePortable: "Portable (self-contained folder)",
    metaModeInstalled: "Installed (Windows AppData)",
    metaAntigravityLabel: "Antigravity 2.0",
    metaNotDetectedYet: "Not detected yet",
    metaChangeButton: "Change",
    metaSpacesFolderLabel: "Spaces Folder",
    metaCreatorLabel: "Created by",
    metaCreatorValue: "Keith Li · keithli.com",
    gotItButton: "Got It",
    noticeLoadFailed: (err) => `Could not load Spaces: ${err}`,
    noticePreviewCannotCreate:
      "Desktop bridge is inactive in browser preview. Run OrbitSpaces.exe to create and launch Spaces.",
    noticeCreatedAndLaunched: (name) =>
      `Created "${name}" and opened Antigravity 2.0. Sign in with your other Google account inside the new window.`,
    noticeCreatedOnly: (name, hasShortcut) =>
      `Created "${name}".${hasShortcut ? " Added Desktop & Start Menu shortcut." : ""}`,
    noticeSavedChanges: (name) => `Saved changes for "${name}".`,
    noticePreviewCannotLaunch: "Run OrbitSpaces.exe to launch Antigravity 2.0 Spaces.",
    noticeOpenedSignedIn: (name, email) =>
      `Opened "${name}" (${email ?? "Google account"}).`,
    noticeOpenedFirstSignIn: (name) =>
      `Opened "${name}". Sign in with your Google account once inside Antigravity 2.0.`,
    noticeClosedSpace: (name) => `Closed "${name}".`,
    noticeShortcutAdded: (shortcutName) =>
      `Added "${shortcutName}" to your Desktop & Start Menu.`,
    noticeShortcutRemoved: (name) => `Removed Desktop & Start Menu shortcuts for "${name}".`,
    noticeRepairedSpace: (name, mb) =>
      `Cleared stale locks and ${mb} MB of temporary cache for "${name}". Your Google sign-in and projects were untouched.`,
    noticeSignedOutSpace: (name) =>
      `Signed out "${name}". Launch it again to sign into a different Google account; your projects, chats, and shortcut stay intact.`,
    noticeRemovedSpace: (name) =>
      `Removed Space "${name}" and its shortcuts. Your real project folders were not touched.`,
    noticeFilePickerDesktopOnly: "File picker is available inside OrbitSpaces.exe.",
    noticeConnectedAntigravity: (path) => `Connected Antigravity 2.0 at ${path}`,
    noticeLanguageSaveFailed: (err) => `Could not save language preference: ${err}`,
    noticeOpenLinkedinFailed: (err) => `Could not open LinkedIn in your browser: ${err}`,
    noticeOpenGithubFailed: (err) => `Could not open GitHub in your browser: ${err}`,
    noticeCopiedPath: "Copied Spaces folder path to clipboard.",
    noticeCopyFailed: "Could not copy path to clipboard.",
    noticeOpenFolderPreviewOnly: "Opening Windows Explorer is available inside OrbitSpaces.exe.",
    termsAcceptedPill: (version) => `Accepted · Terms v${version}`,
    termsTitle: "Terms of Use, Fair Use & Legal Disclaimer",
    termsIntro:
      "Please review these terms before using OrbitSpaces. Accepting them unlocks creating and launching Spaces.",
    termsIntroAccepted:
      "You have accepted these terms for this OrbitSpaces setup. You can review the summary and full legal terms below anytime.",
    termsSummaryTitle: "Quick Summary",
    termsSummaryBullets: [
      "Personal authorized accounts only: built for running separate Google AI / Antigravity accounts you legitimately own.",
      "Zero tolerance for abuse: never farm free-tier quotas, share or pool personal accounts across people, or bypass suspensions.",
      "Local session storage: secondary Spaces save sign-in files in your PC's Space folder; keep your Windows PC and Portable USB drives secure.",
      `Official download source only: get OrbitSpaces exclusively from ${OFFICIAL_GITHUB_DISPLAY} (with SHA-256 checksums) to avoid malware.`,
      "Provided “AS IS” under MIT by Keith Li: independent open-source tool with no affiliation to Google LLC.",
    ],
    termsFullClausesHeading: "Full Terms & Legal Disclaimers",
    termsSection1Title: "1. Intended Fair Use (Authorized Single-User Accounts Only)",
    termsSection1Body:
      "OrbitSpaces is a local Windows profile and shortcut launcher built strictly for legitimate single-user workflows, such as running separate paid Google AI / Antigravity subscriptions you personally own on independent projects, or separating a personal Google account from an authorized work or client Google Workspace account. You must hold lawful authorization for every account used and comply in full with Google's Terms of Service, the Google Antigravity Additional Terms of Service (antigravity.google/terms), applicable third-party model terms, and any employer or Workspace policies.",
    termsSection2Title: "2. Strictly Prohibited Abuse (Zero Tolerance)",
    termsSection2Body:
      "The authors and maintainers STRICTLY FORBID using OrbitSpaces to abuse, circumvent, interfere with, or violate Google's Terms of Service or applicable law. Prohibited misuse includes free-tier, trial, or promotional quota farming (\"Sybil abuse\") with bulk or disposable accounts; sharing, pooling, sublicensing, or reselling individual account entitlements across multiple people; accessing unauthorized accounts or evading prior suspensions; and any harmful automation or service disruption.",
    termsSection3Title: "3. Technical, Credential & Account Risk Disclosure",
    termsSection3Body:
      "Although OrbitSpaces launches Google's unmodified official Antigravity.exe without patching binaries or proxying traffic, Windows keyring isolation (--user-data-dir, USERPROFILE/HOME, SSH_CONNECTION, and local -keyring-unavailable markers) relies on Antigravity's internal fallback behavior, which Google updates may change or break at any time. Secondary Spaces store local file-backed OAuth session files inside <space>\\home\\.gemini\\ protected by Windows filesystem permissions rather than Windows Credential Manager: secure your PC, never use shared/untrusted hosts, never sync Spaces\\ to shared cloud storage, and encrypt removable USB drives (e.g., BitLocker) in Portable Mode. Google LLC retains sole discretion to flag, rate-limit, or suspend access; OrbitSpaces provides zero ToS immunity.",
    termsSection4Title: "4. \"AS IS\" Disclaimer, Zero Maintainer Liability & Non-Affiliation",
    termsSection4Body:
      'Originally created by Keith Li (https://www.linkedin.com/in/keithlihk/ · keithli.com) and provided strictly "AS IS" and "AS AVAILABLE" without warranty of any kind under the MIT License (which governs OrbitSpaces\'s own source code copyright only, requires preserving Keith Li\'s Original Creator Attribution in any reuse of the source code, and grants no rights under third-party Terms of Service). The authors, maintainers, and contributors are NOT responsible or liable for how any user or third party uses or misuses this software, nor for any direct, indirect, incidental, special, exemplary, or consequential damages under any legal theory, including Antigravity restrictions, account flags, suspensions, bans, quota or subscription forfeiture, credential exposure, or data loss. You use OrbitSpaces entirely at your own risk and, to the maximum extent permitted by law, agree to hold the authors harmless from claims arising from your misuse or Terms violations. Maintainers offer zero support for abuse and may modify or discontinue OrbitSpaces at any time. Independent open-source project; not affiliated with or endorsed by Google LLC. Not legal advice.',
    termsAgreeCheckboxLabel:
      "I have read, understood, and agree to the OrbitSpaces Terms of Use, Fair Use Policy, Risk Disclosure, and Legal Disclaimer. I confirm I will only use authorized accounts, accept all risks, and will never abuse this software.",
    termsDeclineExitButton: "Decline & Exit",
    termsAgreeContinueButton: "Agree & Continue",
    termsCloseButton: "Close",
    viewTermsButton: "Terms & Disclaimer",
    footerDisclaimerText: 'MIT "AS IS" · Authorized accounts · Unaffiliated with Google',
    noticeTermsAccepted: "Terms of Use & Legal Disclaimer accepted.",
    noticeTermsSaveFailed: (err) => `Could not save terms acceptance: ${err}`,
    noticeDeclinePreview:
      "Declined in browser preview. In OrbitSpaces.exe, clicking Decline & Exit closes the app immediately.",
    errors: {
      termsAcceptanceRequired:
        "Please review and accept the OrbitSpaces Terms of Use & Legal Disclaimer before creating or launching Spaces.",
      emptySpaceName: "Give your Space a name (for example, 'Account 2' or 'Mobile App').",
      duplicateSpaceName: "Another Space already uses that name or shortcut filename.",
      invalidSpaceId: (detail) => `Invalid space configuration: ${detail}`,
      spaceNotFound: (id) => `Space '${id}' was not found.`,
      spaceNotRunning: "This Space is not currently running.",
      spaceRunningBeforeRepair:
        "Close this Space's Antigravity 2.0 window first before repairing.",
      spaceRunningBeforeSwitchAccount:
        "Close this Space's Antigravity 2.0 window first before switching its Google account.",
      spaceRunningBeforeDelete:
        "Close this Space's Antigravity 2.0 window before deleting it.",
      windowFocusFailed: "Could not bring the Antigravity 2.0 window to the front.",
      stopAccessDenied: (pid) =>
        `Could not close Antigravity 2.0 (PID ${pid}): Access denied. If that window was launched as Administrator, close it directly.`,
      stopTimedOut: (pid) =>
        `Could not close Antigravity 2.0 (PID ${pid}): Process did not exit in time.`,
      antigravityNotFound: (detail) => `Antigravity 2.0 was not found: ${detail}`,
      invalidAntigravityExecutable: (path) =>
        `Selected file must be Google Antigravity 2.0 (Antigravity.exe): ${path}`,
      folderNotFound: (path) => `Folder does not exist: ${path}`,
      createdButShortcutFailed: (name, detail) =>
        `Space '${name}' was created, but shortcut creation failed: ${detail}`,
      createdButLaunchFailed: (name, detail) =>
        `Space '${name}' was created, but launching Antigravity 2.0 failed: ${detail}`,
      updatedButShortcutFailed: (name, detail) =>
        `Space '${name}' was updated, but shortcut sync failed: ${detail}`,
      antigravityPathSavedButShortcutFailed: (name, detail) =>
        `Saved the new Antigravity 2.0 path, but refreshing the shortcut for '${name}' failed: ${detail}`,
      shortcutFailed: (detail) => `Shortcut error: ${detail}`,
      processFailed: (detail) => `Process error: ${detail}`,
      ioFailed: (detail) => `I/O error: ${detail}`,
      jsonFailed: (detail) => `JSON error: ${detail}`,
      taskJoinFailed: (detail) => `Background task error: ${detail}`,
    },
  },

  "zh-TW": {
    documentTitle: "OrbitSpaces | Antigravity 2.0 多帳號獨立空間",
    navAriaLabel: "OrbitSpaces 導覽列",
    portableBadge: "可攜版",
    creatorFullCredit: "OrbitSpaces by Keith Li - 在 LinkedIn 追蹤我",
    creatorCreditAria: "OrbitSpaces by Keith Li - 在 LinkedIn 追蹤我（於瀏覽器開啟）",
    followLinkedinAction: "追蹤 LinkedIn",
    metaLinkedinAria: "追蹤 LinkedIn：Keith Li（於瀏覽器開啟）",
    officialGithubLink: "官方 GitHub",
    officialGithubAria: "在瀏覽器開啟 OrbitSpaces 官方 GitHub 儲存庫（驗證官方下載來源）",
    verifyOnGithubAction: "前往 GitHub 驗證",
    metaSourceLabel: "官方來源",
    metaSourceValue: OFFICIAL_GITHUB_DISPLAY,
    officialSourceSecurityNote:
      "安全提醒：請僅從官方 GitHub Releases 下載 OrbitSpaces（附 SHA-256 校驗碼），切勿執行來路不明的修改版以免遭受惡意程式侵害。",
    footerAriaLabel: "原創作者資訊、官方來源與免責聲明",
    statusActiveSpaces: (count) => `${count} 個空間執行中`,
    statusReady: "Antigravity 2.0 已就緒",
    statusLocateAntigravity: "指定 Antigravity 2.0 路徑",
    statusBrowserPreview: "瀏覽器預覽",
    languageSwitcherLabel: "介面語言",
    settingsButtonLabel: "設定",
    helpButtonLabel: "說明",
    helpButtonTitle: "運作原理與關於 OrbitSpaces",
    newSpaceButton: "新增空間",
    bootLoadingLabel: "正在載入 OrbitSpaces 空間…",
    previewBannerBeforeCode: "預覽模式：請在 Windows 上執行 ",
    previewBannerAfterCode: " 以建立實際的 Antigravity 2.0 空間與桌面捷徑。",
    dismissNoticeAria: "關閉提示",
    primarySectionAria: "主程式 Antigravity 2.0 帳號",
    primaryTitle: "主程式 Antigravity 2.0",
    primarySignedIn: "已登入",
    primaryNote: "OrbitSpaces 不會更動主程式設定，請繼續使用原本的 Antigravity 圖示開啟主帳號。",
    primaryStateActive: "執行中",
    primaryStateMain: "主帳號",
    welcomeSectionAria: "歡迎指南",
    welcomeHeadline: "在 Windows 同時並排執行多個 Antigravity 2.0 帳號。",
    welcomeSubtitle:
      "為每個合法擁有的 Google 帳號建立專屬空間、彩色徽章桌面捷徑與獨立專案，啟動後背景零記憶體佔用 (0 MB)。",
    hideWelcomeGuide: "隱藏指南",
    showWelcomeGuide: "顯示歡迎指南",
    welcomeGuidePill: "快速指南",
    step1Title: "建立空間",
    step1Body: "取一個好辨識的名稱並選擇柔和視窗色調，讓每個視窗一眼就能分辨。",
    step2Title: "登入一次即可",
    step2Body: "在全新的 Antigravity 2.0 視窗內直接登入另一個 Google 帳號。",
    step3Title: "隨時一鍵啟動",
    step3Body: "直接雙擊桌面或開始功能表捷徑即可開啟，不需要讓 OrbitSpaces 常駐背景。",
    createFirstSpaceCta: "建立第一個空間",
    howIsolationWorks: "運作原理",
    spacesHeading: "帳號空間",
    spacesHint: "關閉 OrbitSpaces 後，已開啟的 Antigravity 2.0 視窗仍會繼續運作。",
    accountSignedInGeneric: "已登入 Google 帳號",
    accountSignInAgainTag: "請重新登入",
    accountFirstLaunchPlaceholder: "首次啟動時登入 Google 帳號",
    spaceRunningState: (ramMb) => `執行中${ramMb !== null ? ` · ${ramMb} MB` : ""}`,
    spaceReadyState: "就緒",
    duplicateQuotaPrefix: "與 ",
    duplicateQuotaSuffix: " 使用相同的 Google 帳號，額度會共用。",
    switchAccountButton: "切換帳號",
    shortcutActivePill: "桌面與開始捷徑",
    noShortcutPill: "未建立桌面捷徑",
    skillsSharedPill: "已共用技能與外掛",
    isolatedPluginsPill: "獨立外掛環境",
    bringToFront: "切換至視窗",
    closeWindow: "關閉視窗",
    launchAntigravity: "啟動 Antigravity",
    moreActionsLabel: "更多",
    menuEditSpace: "編輯空間…",
    menuAddShortcut: "加入桌面捷徑",
    menuRemoveShortcut: "移除桌面捷徑",
    menuOpenSpaceFolder: "開啟空間資料夾",
    menuSwitchAccount: "切換 Google 帳號…",
    menuClearCache: "清除快取與鎖定檔",
    menuClearCacheRunning: "清除快取與鎖定檔（請先關閉視窗）",
    menuDeleteSpace: "刪除空間…",
    busyLaunching: "啟動中…",
    busyFocusing: "切換中…",
    busyClosing: "關閉中…",
    busyCreating: "建立中…",
    busySaving: "儲存中…",
    busyCleaning: "清理中…",
    busySigningOut: "登出中…",
    busyDeleting: "刪除中…",
    busyClosingAndSigningOut: "正在關閉並登出…",
    busyClosingAndDeleting: "正在關閉並刪除…",
    closeModalAria: "關閉視窗",
    createModalTitle: "建立新空間",
    editModalTitle: "編輯空間",
    spaceNameLabel: "空間名稱",
    spaceNamePlaceholder: "例如：Account 2、副專案、接案應用",
    defaultSpaceName: (n) => `帳號 ${n}`,
    duplicateSpaceNameError: "已有其他空間使用此名稱或相同捷徑檔名。",
    editRunningSpaceHint: "視窗色調與共用技能／外掛變更將於下次啟動此空間時生效。",
    windowTintLabel: "視窗色調與捷徑徽章",
    themeLabels: {
      indigo: "星雲靛藍",
      emerald: "極光翠綠",
      amber: "日冕琥珀",
      rose: "新星玫瑰",
      cyan: "冰川青藍",
      obsidian: "純粹曜黑",
    },
    toggleShortcutTitle: "加入彩色徽章捷徑至桌面與開始功能表",
    toggleShortcutDesc: "圖示會附帶此空間的專屬色標，隨時雙擊直接開啟，無須背景常駐。",
    toggleSkillsTitle: "共用我已安裝的技能、外掛與偏好設定",
    toggleSkillsDesc:
      "安全複用主程式已安裝的技能、外掛與權限預設；Google 登入、專案與對話紀錄維持 100% 獨立。",
    cancelButton: "取消",
    createOnlyButton: "僅建立",
    createAndLaunchButton: "建立並啟動",
    saveChangesButton: "儲存變更",
    switchModalTitle: (name) => `要登出「${name}」嗎？`,
    switchModalRunningNote:
      "此空間目前正在執行。點擊「關閉視窗並登出」會先關閉其 Antigravity 2.0 視窗，再清除儲存的 Google 登入狀態。",
    switchModalBodyBeforeName: (email) =>
      `此操作只會清除${email ? ` (${email}) ` : ""}儲存於 `,
    switchModalBodyAfterName:
      " 的 Google 登入工作階段，讓您下次啟動時可改用其他 Google 帳號登入。您的專案、對話紀錄、色調與桌面捷徑皆不會受影響。",
    signOutSpaceButton: "登出此空間",
    closeAndSignOutButton: "關閉視窗並登出",
    deleteModalTitle: (name) => `要刪除「${name}」嗎？`,
    deleteModalRunningNote:
      "此空間目前正在執行。點擊「關閉視窗並刪除」會先關閉其 Antigravity 2.0 視窗，再移除此空間。",
    deleteModalBody:
      "此操作會移除此空間獨立的 Google 登入工作階段、對話紀錄與桌面／開始功能表捷徑。您實際的專案資料夾、桌面檔案以及主程式已安裝的外掛絕不會被刪除。",
    deleteSpaceButton: "刪除空間",
    closeAndDeleteButton: "關閉視窗並刪除",
    settingsModalTitle: "設定",
    settingsLanguageLabel: "介面語言",
    settingsOpenFolderButton: "開啟資料夾",
    settingsCopyPathButton: "複製路徑",
    settingsLegalLabel: "條款與法務",
    settingsProxyLabel: "全域代理",
    settingsProxyEnableLabel: "啟用",
    settingsProxyPlaceholder: "http://user:pass@host:port",
    settingsProxySaveButton: "儲存",
    settingsProxyCheckButton: "檢查",
    settingsProxyCheckingLabel: "檢查中...",
    noticeProxySaved: (enabled) =>
      enabled
        ? "全域代理已儲存，請重新啟動已開啟的空間以套用。"
        : "全域代理已停用，請重新啟動已開啟的空間以套用。",
    guideModalTitle: "OrbitSpaces 運作原理",
    guideItem1Title: "100% 獨立 Google 帳號空間",
    guideItem1Body:
      "每個空間都在專屬私密資料夾內運作，確保不同 Google 帳號的登入彼此不互覆寫，同時完全不更動您的主程式 Antigravity 2.0。",
    guideItem2Title: "彩色徽章桌面捷徑（背景 0 MB 佔用）",
    guideItem2Body:
      "每個空間都會產生對應色標的桌面與開始功能表捷徑。雙擊即可直接啟動該 Antigravity 2.0 視窗並立即結束 OrbitSpaces。",
    guideItem3Title: "共用技能預設與更新後自動清理",
    guideItem3Body:
      "空間可安全共用您已安裝的技能、外掛與權限預設，並保持專案與對話獨立，在 Antigravity 更新後也會自動清除過期快取。點擊「Restart to Update」當下只會先關閉該視窗，其他空間會維持開啟約 10 秒後才被 Google 更新程式透過 Stop-Process 背景強制關閉以替換 Antigravity.exe：更新前請先讓執行中的 Agent 任務完成並手動關閉各空間視窗，再由主程式執行更新。",
    metaVersionLabel: "版本",
    metaModeLabel: "運作模式",
    metaModePortable: "可攜版（資料夾獨立封裝）",
    metaModeInstalled: "安裝版（Windows AppData）",
    metaAntigravityLabel: "Antigravity 2.0",
    metaNotDetectedYet: "尚未偵測到",
    metaChangeButton: "變更",
    metaSpacesFolderLabel: "空間資料夾",
    metaCreatorLabel: "原創作者",
    metaCreatorValue: "Keith Li · keithli.com",
    gotItButton: "知道了",
    noticeLoadFailed: (err) => `無法載入空間清單：${err}`,
    noticePreviewCannotCreate:
      "瀏覽器預覽模式下無法使用桌面橋接。請執行 OrbitSpaces.exe 來建立並啟動空間。",
    noticeCreatedAndLaunched: (name) =>
      `已建立「${name}」並開啟 Antigravity 2.0。請在新視窗中登入另一個 Google 帳號。`,
    noticeCreatedOnly: (name, hasShortcut) =>
      `已建立「${name}」。${hasShortcut ? "已加入桌面與開始功能表捷徑。" : ""}`,
    noticeSavedChanges: (name) => `已儲存「${name}」的設定變更。`,
    noticePreviewCannotLaunch: "請執行 OrbitSpaces.exe 來啟動 Antigravity 2.0 空間。",
    noticeOpenedSignedIn: (name, email) =>
      `已開啟「${name}」（${email ?? "Google 帳號"}）。`,
    noticeOpenedFirstSignIn: (name) =>
      `已開啟「${name}」。請在 Antigravity 2.0 視窗中登入一次 Google 帳號。`,
    noticeClosedSpace: (name) => `已關閉「${name}」。`,
    noticeShortcutAdded: (shortcutName) =>
      `已將「${shortcutName}」加入桌面與開始功能表。`,
    noticeShortcutRemoved: (name) => `已移除「${name}」的桌面與開始功能表捷徑。`,
    noticeRepairedSpace: (name, mb) =>
      `已清除「${name}」的過期鎖定檔與 ${mb} MB 暫存快取，您的 Google 登入與專案不受影響。`,
    noticeSignedOutSpace: (name) =>
      `已登出「${name}」。重新啟動即可登入其他 Google 帳號，您的專案、對話與捷徑均完整保留。`,
    noticeRemovedSpace: (name) =>
      `已移除空間「${name}」與其捷徑。您實際的專案資料夾未被更動。`,
    noticeFilePickerDesktopOnly: "檔案選擇器僅可在 OrbitSpaces.exe 內使用。",
    noticeConnectedAntigravity: (path) => `已連結 Antigravity 2.0：${path}`,
    noticeLanguageSaveFailed: (err) => `無法儲存介面語言設定：${err}`,
    noticeOpenLinkedinFailed: (err) => `無法在瀏覽器開啟 LinkedIn：${err}`,
    noticeOpenGithubFailed: (err) => `無法在瀏覽器開啟 GitHub：${err}`,
    noticeCopiedPath: "已複製空間資料夾路徑至剪貼簿。",
    noticeCopyFailed: "無法複製路徑至剪貼簿。",
    noticeOpenFolderPreviewOnly: "開啟 Windows 檔案總管僅可在 OrbitSpaces.exe 內使用。",
    termsAcceptedPill: (version) => `已同意 · 條款 v${version}`,
    termsTitle: "使用條款、合理使用政策與免責聲明",
    termsIntro: "使用 OrbitSpaces 前請詳閱以下條款。同意後即可建立並啟動空間。",
    termsIntroAccepted:
      "您已同意此 OrbitSpaces 環境的使用條款。您可隨時於下方查閱重點摘要與完整法律條款。",
    termsSummaryTitle: "重點摘要",
    termsSummaryBullets: [
      "僅限合法授權之個人帳號：專為並排使用您本人擁有的 Google AI / Antigravity 帳號而設。",
      "嚴格禁止濫用：不得用於刷取免費額度、多人共享個人帳號或規避停權限制。",
      "本機儲存登入狀態：次要空間會將工作階段存於電腦資料夾中；請妥善保護電腦與可攜隨身碟。",
      `認明唯一官方下載來源：請僅從 ${OFFICIAL_GITHUB_DISPLAY} 下載（附 SHA-256 校驗碼），防範惡意竄改軟體。`,
      "由 Keith Li 依 MIT 授權「現況」提供：獨立開源工具，與 Google LLC 無任何關聯。",
    ],
    termsFullClausesHeading: "完整條款與法律免責聲明",
    termsSection1Title: "1. 合理使用範圍（僅限合法授權之個人帳號）",
    termsSection1Body:
      "OrbitSpaces 是專為單一使用者合法多帳號工作流程設計的本機 Windows 設定檔與捷徑啟動器，例如在獨立專案上並排使用您個人合法付費的多個 Google AI / Antigravity 訂閱方案，或將個人 Google 帳號與經授權的工作／客戶 Google Workspace 帳號乾淨隔離。您必須對所登入的每個帳號擁有合法使用權，並完整遵守 Google 服務條款、Google Antigravity 附加服務條款 (antigravity.google/terms)、第三方模型條款及所屬組織政策。",
    termsSection2Title: "2. 嚴格禁止濫用行為（零容忍）",
    termsSection2Body:
      "作者與維護者「嚴格禁止」將 OrbitSpaces 用於濫用、規避、干擾或違反 Google 服務條款或相關法規的任何行為，包含但不限於：建立、輪替或操作大量免費／一次性帳號以套取免費或試用額度（Sybil 濫用）；將個人帳號權益跨多人共享、合併額度、轉授或轉售；未經授權存取帳號或規避既有停權限制；以及任何破壞服務或違法自動化行為。",
    termsSection3Title: "3. 技術、憑證與帳號風險揭露（風險自負）",
    termsSection3Body:
      "雖然 OrbitSpaces 啟動未修改的官方 Antigravity.exe 且不注入程式或代理流量，但 Windows 金鑰隔離（--user-data-dir、USERPROFILE/HOME、SSH_CONNECTION 與本機 -keyring-unavailable 標記）依賴 Antigravity 內部環境與檔案儲存備援機制，未來官方更新可能隨時變更或失效。次要空間會將 OAuth 工作階段檔案存於 <space>\\home\\.gemini\\ 本機目錄（受 Windows 檔案權限保護而非 Windows 認證管理員）：請確保電腦安全、勿於公用或不信任主機使用、勿將 Spaces\\ 同步至公開／共用雲端，並在隨身碟使用可攜版時啟用加密（如 BitLocker）。Google LLC 保留條款解釋、限流與停權之唯一決定權，使用 OrbitSpaces 不提供任何免責或防封鎖保證。",
    termsSection4Title: "4. 「現況」免責聲明、維護者零責任與非關聯聲明",
    termsSection4Body:
      "本專案由 Keith Li (https://www.linkedin.com/in/keithlihk/ · keithli.com) 原創建立，依據 MIT 授權以「現況 (AS IS)」及「可用現狀」提供，不附帶任何明示或默示保證（MIT 授權僅規範 OrbitSpaces 原始碼著作權，任何使用本原始碼之衍生或再散佈均須保留 Keith Li 的原創作者歸屬聲明，且不授予任何第三方服務條款下之權利或豁免）。作者、維護者與貢獻者「不對任何人使用或濫用本軟體的方式承擔任何責任」，亦不對因使用本軟體所引起的任何直接、間接、附帶、特殊或衍生損害負責，包含但不限於 Antigravity 存取受限、帳號標記、停權、封鎖、額度或訂閱損失、憑證外洩或資料遺失。您須自行承擔全部風險，並在法律允許的最大範圍內免除作者因您的濫用或違約所生之責任。維護者不對濫用行為提供任何支援，且保留隨時修改或停止發布之權利。本專案為獨立開源工具，與 Google LLC 無任何關聯或背書關係。本聲明不構成法律意見。",
    termsAgreeCheckboxLabel:
      "我已詳閱、理解並同意 OrbitSpaces 使用條款、合理使用政策、風險揭露與免責聲明。我確認僅使用合法授權帳號、自行承擔所有風險，且絕不濫用本軟體。",
    termsDeclineExitButton: "不同意並結束",
    termsAgreeContinueButton: "同意並繼續",
    termsCloseButton: "關閉",
    viewTermsButton: "條款與免責聲明",
    footerDisclaimerText: "MIT「現況」授權 · 僅限合法授權帳號 · 與 Google LLC 無關",
    noticeTermsAccepted: "已確認同意使用條款與免責聲明。",
    noticeTermsSaveFailed: (err) => `無法儲存條款同意紀錄：${err}`,
    noticeDeclinePreview:
      "瀏覽器預覽模式下已拒絕條款。在 OrbitSpaces.exe 中點擊「不同意並結束」將立即關閉程式。",
    errors: {
      termsAcceptanceRequired: "建立或啟動空間前，請先閱讀並同意 OrbitSpaces 使用條款與免責聲明。",
      emptySpaceName: "請為您的空間取一個名稱（例如「Account 2」或「行動專案」）。",
      duplicateSpaceName: "已有其他空間使用該名稱或相同捷徑檔名。",
      invalidSpaceId: (detail) => `無效的空間設定：${detail}`,
      spaceNotFound: (id) => `找不到空間「${id}」。`,
      spaceNotRunning: "此空間目前並未執行。",
      spaceRunningBeforeRepair: "修復前，請先關閉此空間的 Antigravity 2.0 視窗。",
      spaceRunningBeforeSwitchAccount: "切換 Google 帳號前，請先關閉此空間的 Antigravity 2.0 視窗。",
      spaceRunningBeforeDelete: "刪除前，請先關閉此空間的 Antigravity 2.0 視窗。",
      windowFocusFailed: "無法將 Antigravity 2.0 視窗切換到最前方。",
      stopAccessDenied: (pid) =>
        `無法關閉 Antigravity 2.0（PID ${pid}）：存取被拒。若該視窗以系統管理員身分啟動，請直接手動關閉。`,
      stopTimedOut: (pid) => `無法關閉 Antigravity 2.0（PID ${pid}）：程式未在時限內結束。`,
      antigravityNotFound: (detail) => `找不到 Antigravity 2.0：${detail}`,
      invalidAntigravityExecutable: (path) =>
        `選擇的檔案必須是 Google Antigravity 2.0（Antigravity.exe）：${path}`,
      folderNotFound: (path) => `找不到資料夾：${path}`,
      createdButShortcutFailed: (name, detail) =>
        `已建立空間「${name}」，但建立捷徑失敗：${detail}`,
      createdButLaunchFailed: (name, detail) =>
        `已建立空間「${name}」，但啟動 Antigravity 2.0 失敗：${detail}`,
      updatedButShortcutFailed: (name, detail) =>
        `已更新空間「${name}」，但同步捷徑失敗：${detail}`,
      antigravityPathSavedButShortcutFailed: (name, detail) =>
        `已儲存新的 Antigravity 2.0 路徑，但重新整理「${name}」的捷徑失敗：${detail}`,
      shortcutFailed: (detail) => `捷徑錯誤：${detail}`,
      processFailed: (detail) => `處理程序錯誤：${detail}`,
      ioFailed: (detail) => `檔案 I/O 錯誤：${detail}`,
      jsonFailed: (detail) => `JSON 設定錯誤：${detail}`,
      taskJoinFailed: (detail) => `背景工作錯誤：${detail}`,
    },
  },

  "zh-CN": {
    documentTitle: "OrbitSpaces | Antigravity 2.0 多账号独立空间",
    navAriaLabel: "OrbitSpaces 导航栏",
    portableBadge: "便携版",
    creatorFullCredit: "OrbitSpaces by Keith Li - 在 LinkedIn 关注我",
    creatorCreditAria: "OrbitSpaces by Keith Li - 在 LinkedIn 关注我（在浏览器打开）",
    followLinkedinAction: "关注 LinkedIn",
    metaLinkedinAria: "关注 LinkedIn：Keith Li（在浏览器打开）",
    officialGithubLink: "官方 GitHub",
    officialGithubAria: "在浏览器中打开 OrbitSpaces 官方 GitHub 仓库（验证官方下载来源）",
    verifyOnGithubAction: "前往 GitHub 验证",
    metaSourceLabel: "官方来源",
    metaSourceValue: OFFICIAL_GITHUB_DISPLAY,
    officialSourceSecurityNote:
      "安全提醒：请仅从官方 GitHub Releases 下载 OrbitSpaces（附 SHA-256 校验和），切勿运行来路不明的修改版以免遭受恶意软件侵害。",
    footerAriaLabel: "原创作者信息、官方来源与免责声明",
    statusActiveSpaces: (count) => `${count} 个空间运行中`,
    statusReady: "Antigravity 2.0 已就绪",
    statusLocateAntigravity: "指定 Antigravity 2.0 路径",
    statusBrowserPreview: "浏览器预览",
    languageSwitcherLabel: "界面语言",
    settingsButtonLabel: "设置",
    helpButtonLabel: "帮助",
    helpButtonTitle: "工作原理与关于 OrbitSpaces",
    newSpaceButton: "新建空间",
    bootLoadingLabel: "正在加载 OrbitSpaces 空间…",
    previewBannerBeforeCode: "预览模式：请在 Windows 上运行 ",
    previewBannerAfterCode: " 以创建真实的 Antigravity 2.0 空间和桌面快捷方式。",
    dismissNoticeAria: "关闭提示",
    primarySectionAria: "主程序 Antigravity 2.0 账号",
    primaryTitle: "主程序 Antigravity 2.0",
    primarySignedIn: "已登录",
    primaryNote: "OrbitSpaces 不会改动主程序配置，请继续使用原来的 Antigravity 图标打开主账号。",
    primaryStateActive: "运行中",
    primaryStateMain: "主账号",
    welcomeSectionAria: "欢迎指南",
    welcomeHeadline: "在 Windows 上同时并行运行多个 Antigravity 2.0 账号。",
    welcomeSubtitle:
      "为每个合法拥有的 Google 账号创建专属空间、彩色徽章桌面快捷方式与独立项目，启动后后台零内存占用 (0 MB)。",
    hideWelcomeGuide: "隐藏指南",
    showWelcomeGuide: "显示欢迎指南",
    welcomeGuidePill: "快速指南",
    step1Title: "创建空间",
    step1Body: "取一个易辨认的名称并挑选柔和窗口色调，让每个打开的窗口一目了然。",
    step2Title: "登录一次即可",
    step2Body: "在全新的 Antigravity 2.0 窗口内直接登录另一个 Google 账号。",
    step3Title: "随时一键启动",
    step3Body: "直接双击桌面或开始菜单快捷方式即可启动，无需 OrbitSpaces 常驻后台。",
    createFirstSpaceCta: "创建第一个空间",
    howIsolationWorks: "工作原理",
    spacesHeading: "账号空间",
    spacesHint: "关闭 OrbitSpaces 后，正在运行的 Antigravity 2.0 窗口仍会保持打开。",
    accountSignedInGeneric: "已登录 Google 账号",
    accountSignInAgainTag: "请重新登录",
    accountFirstLaunchPlaceholder: "首次启动时登录 Google 账号",
    spaceRunningState: (ramMb) => `运行中${ramMb !== null ? ` · ${ramMb} MB` : ""}`,
    spaceReadyState: "就绪",
    duplicateQuotaPrefix: "与 ",
    duplicateQuotaSuffix: " 使用相同的 Google 账号，配额会共享。",
    switchAccountButton: "切换账号",
    shortcutActivePill: "桌面与开始快捷方式",
    noShortcutPill: "未创建桌面快捷方式",
    skillsSharedPill: "已共享技能与插件",
    isolatedPluginsPill: "独立插件环境",
    bringToFront: "切到前台",
    closeWindow: "关闭窗口",
    launchAntigravity: "启动 Antigravity",
    moreActionsLabel: "更多",
    menuEditSpace: "编辑空间…",
    menuAddShortcut: "添加桌面快捷方式",
    menuRemoveShortcut: "移除桌面快捷方式",
    menuOpenSpaceFolder: "打开空间文件夹",
    menuSwitchAccount: "切换 Google 账号…",
    menuClearCache: "清理缓存与锁文件",
    menuClearCacheRunning: "清理缓存与锁文件（请先关闭窗口）",
    menuDeleteSpace: "删除空间…",
    busyLaunching: "启动中…",
    busyFocusing: "切换中…",
    busyClosing: "关闭中…",
    busyCreating: "创建中…",
    busySaving: "保存中…",
    busyCleaning: "清理中…",
    busySigningOut: "退出中…",
    busyDeleting: "删除中…",
    busyClosingAndSigningOut: "正在关闭并退出…",
    busyClosingAndDeleting: "正在关闭并删除…",
    closeModalAria: "关闭弹窗",
    createModalTitle: "创建新空间",
    editModalTitle: "编辑空间",
    spaceNameLabel: "空间名称",
    spaceNamePlaceholder: "例如：Account 2、副项目、客户应用",
    defaultSpaceName: (n) => `账号 ${n}`,
    duplicateSpaceNameError: "已有其他空间使用此名称或相同快捷方式文件名。",
    editRunningSpaceHint: "窗口色调与共享技能/插件更改将在下次启动此空间时生效。",
    windowTintLabel: "窗口色调与快捷方式徽章",
    themeLabels: {
      indigo: "星云靛蓝",
      emerald: "极光翠绿",
      amber: "日冕琥珀",
      rose: "新星玫瑰",
      cyan: "冰川青蓝",
      obsidian: "纯粹曜黑",
    },
    toggleShortcutTitle: "添加彩色徽章快捷方式到桌面与开始菜单",
    toggleShortcutDesc: "图标自带该空间的专属色标，随时双击直达，无需后台常驻。",
    toggleSkillsTitle: "共享我已安装的技能、插件与预设配置",
    toggleSkillsDesc:
      "安全复用主程序已安装的技能、插件与权限预设；Google 登录、项目与聊天记录保持 100% 隔离。",
    cancelButton: "取消",
    createOnlyButton: "仅创建",
    createAndLaunchButton: "创建并启动",
    saveChangesButton: "保存更改",
    switchModalTitle: (name) => `要退出「${name}」的登录吗？`,
    switchModalRunningNote:
      "此空间当前正在运行。点击「关闭窗口并退出登录」会先关闭其 Antigravity 2.0 窗口，再清除已保存的 Google 登录状态。",
    switchModalBodyBeforeName: (email) =>
      `此操作仅会清除${email ? ` (${email}) ` : ""}保存在 `,
    switchModalBodyAfterName:
      " 中的 Google 登录会话，方便您下次启动时改用其他 Google 账号登录。您的项目、聊天记录、窗口色调与桌面快捷方式均保持不变。",
    signOutSpaceButton: "退出该空间登录",
    closeAndSignOutButton: "关闭窗口并退出登录",
    deleteModalTitle: (name) => `要删除「${name}」吗？`,
    deleteModalRunningNote:
      "此空间当前正在运行。点击「关闭窗口并删除」会先关闭其 Antigravity 2.0 窗口，再移除此空间。",
    deleteModalBody:
      "此操作会移除该空间独立的 Google 登录会话、聊天记录以及桌面/开始菜单快捷方式。您实际的项目文件夹、桌面文件和主程序已安装的插件绝不会被删除。",
    deleteSpaceButton: "删除空间",
    closeAndDeleteButton: "关闭窗口并删除",
    settingsModalTitle: "设置",
    settingsLanguageLabel: "界面语言",
    settingsOpenFolderButton: "打开文件夹",
    settingsCopyPathButton: "复制路径",
    settingsLegalLabel: "条款与法务",
    settingsProxyLabel: "全局代理",
    settingsProxyEnableLabel: "启用",
    settingsProxyPlaceholder: "http://user:pass@host:port",
    settingsProxySaveButton: "保存",
    settingsProxyCheckButton: "检测",
    settingsProxyCheckingLabel: "检测中...",
    noticeProxySaved: (enabled) =>
      enabled
        ? "全局代理已保存，请重启已打开的空间以生效。"
        : "全局代理已关闭，请重启已打开的空间以生效。",
    guideModalTitle: "OrbitSpaces 工作原理",
    guideItem1Title: "100% 独立 Google 账号空间",
    guideItem1Body:
      "每个空间都在专属私密文件夹中运行，确保不同 Google 账号的登录互不覆盖，同时完全不触碰您的主程序 Antigravity 2.0。",
    guideItem2Title: "彩色徽章桌面快捷方式（后台 0 MB 占用）",
    guideItem2Body:
      "每个空间都会生成带有对应色标的桌面和开始菜单快捷方式。双击即可直接打开该 Antigravity 2.0 窗口并立即退出 OrbitSpaces。",
    guideItem3Title: "共享技能预设与更新后自动清理",
    guideItem3Body:
      "空间可安全复用您已安装的技能、插件和权限预设，同时保持项目与对话隔离，在 Antigravity 更新后还会自动清理过期缓存。点击「Restart to Update」最初只会关闭当前窗口，其他空间会保持打开约 10 秒后才被 Google 更新程序通过 Stop-Process 后台强行终止以替换 Antigravity.exe：更新前请先等待运行中的 Agent 任务完成并手动关闭各空间窗口，再由主程序执行更新。",
    metaVersionLabel: "版本",
    metaModeLabel: "运行模式",
    metaModePortable: "便携版（独立文件夹）",
    metaModeInstalled: "安装版（Windows AppData）",
    metaAntigravityLabel: "Antigravity 2.0",
    metaNotDetectedYet: "尚未检测到",
    metaChangeButton: "更改",
    metaSpacesFolderLabel: "空间目录",
    metaCreatorLabel: "原创作者",
    metaCreatorValue: "Keith Li · keithli.com",
    gotItButton: "知道了",
    noticeLoadFailed: (err) => `无法加载空间列表：${err}`,
    noticePreviewCannotCreate:
      "浏览器预览模式下桌面桥接未激活。请运行 OrbitSpaces.exe 来创建并启动空间。",
    noticeCreatedAndLaunched: (name) =>
      `已创建「${name}」并打开 Antigravity 2.0。请在新窗口中登录另一个 Google 账号。`,
    noticeCreatedOnly: (name, hasShortcut) =>
      `已创建「${name}」。${hasShortcut ? "已添加桌面与开始菜单快捷方式。" : ""}`,
    noticeSavedChanges: (name) => `已保存「${name}」的设置更改。`,
    noticePreviewCannotLaunch: "请运行 OrbitSpaces.exe 来启动 Antigravity 2.0 空间。",
    noticeOpenedSignedIn: (name, email) =>
      `已打开「${name}」（${email ?? "Google 账号"}）。`,
    noticeOpenedFirstSignIn: (name) =>
      `已打开「${name}」。请在 Antigravity 2.0 窗口中登录一次 Google 账号。`,
    noticeClosedSpace: (name) => `已关闭「${name}」。`,
    noticeShortcutAdded: (shortcutName) =>
      `已将「${shortcutName}」添加到桌面与开始菜单。`,
    noticeShortcutRemoved: (name) => `已移除「${name}」的桌面与开始菜单快捷方式。`,
    noticeRepairedSpace: (name, mb) =>
      `已清理「${name}」的过期锁文件与 ${mb} MB 临时缓存，您的 Google 登录与项目不受影响。`,
    noticeSignedOutSpace: (name) =>
      `已退出「${name}」的登录。重新启动即可登录其他 Google 账号，您的项目、聊天与快捷方式均完好保留。`,
    noticeRemovedSpace: (name) =>
      `已移除空间「${name}」及其快捷方式。您实际的项目文件夹未被改动。`,
    noticeFilePickerDesktopOnly: "文件选择器仅可在 OrbitSpaces.exe 中使用。",
    noticeConnectedAntigravity: (path) => `已连接 Antigravity 2.0：${path}`,
    noticeLanguageSaveFailed: (err) => `无法保存界面语言设置：${err}`,
    noticeOpenLinkedinFailed: (err) => `无法在浏览器中打开 LinkedIn：${err}`,
    noticeOpenGithubFailed: (err) => `无法在浏览器中打开 GitHub：${err}`,
    noticeCopiedPath: "已复制空间目录路径到剪贴板。",
    noticeCopyFailed: "无法复制路径到剪贴板。",
    noticeOpenFolderPreviewOnly: "打开 Windows 资源管理器仅可在 OrbitSpaces.exe 中使用。",
    termsAcceptedPill: (version) => `已同意 · 条款 v${version}`,
    termsTitle: "使用条款、合理使用政策与免责声明",
    termsIntro: "使用 OrbitSpaces 前请仔细阅读以下条款。同意后即可创建并启动空间。",
    termsIntroAccepted:
      "您已同意当前 OrbitSpaces 环境的使用条款。您可随时在下方查阅核心要点与完整法律条款。",
    termsSummaryTitle: "核心要点",
    termsSummaryBullets: [
      "仅限合法授权的个人账号：专为并行运行您本人拥有的 Google AI / Antigravity 账号而打造。",
      "严格禁止滥用：严禁刷取免费配额、多人共享个人账号或规避既有封禁限制。",
      "本地保存登录会话：次要空间会将登录文件保存在电脑目录中；请妥善保护电脑与便携 U 盘。",
      `认准唯一官方下载来源：请仅从 ${OFFICIAL_GITHUB_DISPLAY} 下载（附 SHA-256 校验和），防范恶意篡改软件。`,
      "由 Keith Li 按 MIT 许可「按现状」提供：独立开源工具，与 Google LLC 无任何关联。",
    ],
    termsFullClausesHeading: "完整条款与法律免责声明",
    termsSection1Title: "1. 合理使用范围（仅限合法授权的个人账号）",
    termsSection1Body:
      "OrbitSpaces 是专为单一用户合法多账号工作流打造的本地 Windows 配置与快捷方式启动器，例如在独立项目上并行使用您个人合法付费的多个 Google AI / Antigravity 订阅套餐，或将个人 Google 账号与获得授权的工作/客户 Google Workspace 账号清晰隔离。您必须对登录的每个账号拥有合法使用权，并完整遵守 Google 服务条款、Google Antigravity 附加服务条款 (antigravity.google/terms)、第三方模型条款及所属组织政策。",
    termsSection2Title: "2. 严格禁止滥用行为（零容忍）",
    termsSection2Body:
      "作者与维护者「严格禁止」将 OrbitSpaces 用于滥用、规避、干扰或违反 Google 服务条款及相关法律法规的任何行为，包括但不限于：创建、轮换或操作批量免费/一次性账号以刷取免费或试用配额（Sybil 滥用）；将个人账号权益跨多人共享、合并配额、转授或转售；未经授权访问账号或规避既有封禁限制；以及任何破坏服务或违法自动化行为。",
    termsSection3Title: "3. 技术、凭据与账号风险披露（风险自担）",
    termsSection3Body:
      "尽管 OrbitSpaces 启动未修改的官方 Antigravity.exe 且不注入程序或代理流量，但 Windows 凭据隔离（--user-data-dir、USERPROFILE/HOME、SSH_CONNECTION 与本地 -keyring-unavailable 标记）依赖 Antigravity 内部环境与文件存储回退机制，未来官方更新可能随时变更或失效。次要空间会将 OAuth 会话文件保存在 <space>\\home\\.gemini\\ 本地目录（受 Windows 文件权限保护而非 Windows 凭据管理器）：请确保电脑安全、切勿在公共或不信任主机上使用、切勿将 Spaces\\ 同步到公开/共享云盘，并在 U 盘使用便携版时启用加密（如 BitLocker）。Google LLC 保留条款解释、限流与封禁的唯一决定权，使用 OrbitSpaces 不提供任何免责或防封禁保证。",
    termsSection4Title: "4. 「按现状」免责声明、维护者零责任与非关联声明",
    termsSection4Body:
      "本项目由 Keith Li (https://www.linkedin.com/in/keithlihk/ · keithli.com) 原创创建，依据 MIT 许可证按「现状 (AS IS)」及「可用现状」提供，不附带任何明示或默示担保（MIT 许可证仅规范 OrbitSpaces 源代码著作权，任何使用本源代码的衍生或再分发均须保留 Keith Li 的原创作者归属声明，且不授予任何第三方服务条款下的权利或豁免）。作者、维护者与贡献者「不对任何人使用或滥用本软件的方式承担任何责任」，亦不对因使用本软件引起的任何直接、间接、附带、特殊或后果性损害负责，包括但不限于 Antigravity 访问受限、账号标记、停用、封禁、配额或订阅损失、凭据泄露或数据丢失。您须自行承担全部风险，并在法律允许的最大范围内免除作者因您的滥用或违约产生的责任。维护者不对滥用行为提供任何支持，并保留随时修改或停止发布的权利。本项目为独立开源工具，与 Google LLC 无任何关联或背书关系。本声明不构成法律建议。",
    termsAgreeCheckboxLabel:
      "我已仔细阅读、理解并同意 OrbitSpaces 使用条款、合理使用政策、风险披露与免责声明。我确认仅使用合法授权账号、自行承担全部风险，并绝不滥用本软件。",
    termsDeclineExitButton: "不同意并退出",
    termsAgreeContinueButton: "同意并继续",
    termsCloseButton: "关闭",
    viewTermsButton: "条款与免责声明",
    footerDisclaimerText: "MIT「按现状」许可 · 仅限合法授权账号 · 与 Google LLC 无关",
    noticeTermsAccepted: "已确认同意使用条款与免责声明。",
    noticeTermsSaveFailed: (err) => `无法保存条款同意记录：${err}`,
    noticeDeclinePreview:
      "浏览器预览模式下已拒绝条款。在 OrbitSpaces.exe 中点击「不同意并退出」将立即关闭程序。",
    errors: {
      termsAcceptanceRequired: "创建或启动空间前，请先阅读并同意 OrbitSpaces 使用条款与免责声明。",
      emptySpaceName: "请为您的空间取一个名称（例如「Account 2」或「移动项目」）。",
      duplicateSpaceName: "已有其他空间使用该名称或相同快捷方式文件名。",
      invalidSpaceId: (detail) => `无效的空间配置：${detail}`,
      spaceNotFound: (id) => `找不到空间「${id}」。`,
      spaceNotRunning: "此空间当前并未运行。",
      spaceRunningBeforeRepair: "修复前，请先关闭此空间的 Antigravity 2.0 窗口。",
      spaceRunningBeforeSwitchAccount: "切换 Google 账号前，请先关闭此空间的 Antigravity 2.0 窗口。",
      spaceRunningBeforeDelete: "删除前，请先关闭此空间的 Antigravity 2.0 窗口。",
      windowFocusFailed: "无法将 Antigravity 2.0 窗口切换到前台。",
      stopAccessDenied: (pid) =>
        `无法关闭 Antigravity 2.0（PID ${pid}）：访问被拒绝。如果该窗口是以管理员身份启动的，请直接手动关闭。`,
      stopTimedOut: (pid) => `无法关闭 Antigravity 2.0（PID ${pid}）：进程未在规定时间内退出。`,
      antigravityNotFound: (detail) => `找不到 Antigravity 2.0：${detail}`,
      invalidAntigravityExecutable: (path) =>
        `选择的文件必须是 Google Antigravity 2.0（Antigravity.exe）：${path}`,
      folderNotFound: (path) => `找不到文件夹：${path}`,
      createdButShortcutFailed: (name, detail) =>
        `已创建空间「${name}」，但创建快捷方式失败：${detail}`,
      createdButLaunchFailed: (name, detail) =>
        `已创建空间「${name}」，但启动 Antigravity 2.0 失败：${detail}`,
      updatedButShortcutFailed: (name, detail) =>
        `已更新空间「${name}」，但同步快捷方式失败：${detail}`,
      antigravityPathSavedButShortcutFailed: (name, detail) =>
        `已保存新的 Antigravity 2.0 路径，但刷新「${name}」的快捷方式失败：${detail}`,
      shortcutFailed: (detail) => `快捷方式错误：${detail}`,
      processFailed: (detail) => `进程错误：${detail}`,
      ioFailed: (detail) => `文件 I/O 错误：${detail}`,
      jsonFailed: (detail) => `JSON 配置错误：${detail}`,
      taskJoinFailed: (detail) => `后台任务错误：${detail}`,
    },
  },
};

