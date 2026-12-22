import { LANGUAGE_OPTIONS, type UiLanguage, type UiMessages } from "../i18n.ts";
import { BrandMark, IconHelp, IconPlus, IconSettings } from "../icons.tsx";

interface ToolbarProps {
  desktopBridge: boolean;
  portableMode: boolean;
  antigravityFound: boolean;
  antigravityPath: string | null;
  activeCount: number;
  uiLanguage: UiLanguage;
  isBusy: boolean;
  t: UiMessages;
  onSelectLanguage: (lang: UiLanguage) => void;
  onLocateAntigravity: () => void;
  onOpenSettings: () => void;
  onOpenGuide: () => void;
  onOpenCreate: () => void;
}

export function Toolbar({
  desktopBridge,
  portableMode,
  antigravityFound,
  antigravityPath,
  activeCount,
  uiLanguage,
  isBusy,
  t,
  onSelectLanguage,
  onLocateAntigravity,
  onOpenSettings,
  onOpenGuide,
  onOpenCreate,
}: ToolbarProps) {
  return (
    <header className="app-toolbar">
      <nav className="toolbar-inner" aria-label={t.navAriaLabel}>
        <div className="toolbar-brand">
          <BrandMark />
          <div className="brand-inline">
            <h1>OrbitSpaces</h1>
            {portableMode && <span className="mode-pill">{t.portableBadge}</span>}
          </div>

          {desktopBridge ? (
            antigravityFound ? (
              <span className="status-chip ready tabular" title={antigravityPath ?? ""}>
                <span className="status-dot ready" />
                {activeCount > 0 ? t.statusActiveSpaces(activeCount) : t.statusReady}
              </span>
            ) : (
              <button type="button" className="status-chip warn" onClick={onLocateAntigravity}>
                {t.statusLocateAntigravity}
              </button>
            )
          ) : (
            <span className="status-chip preview">{t.statusBrowserPreview}</span>
          )}
        </div>

        <div className="toolbar-controls">
          <div className="lang-switch" role="group" aria-label={t.languageSwitcherLabel}>
            {LANGUAGE_OPTIONS.map((opt) => (
              <button
                key={opt.code}
                type="button"
                lang={opt.code}
                className={uiLanguage === opt.code ? "lang-btn active" : "lang-btn"}
                aria-pressed={uiLanguage === opt.code}
                title={opt.ariaLabel}
                onClick={() => onSelectLanguage(opt.code)}
              >
                {opt.shortLabel}
              </button>
            ))}
          </div>

          <button type="button" className="toolbar-btn" onClick={onOpenSettings}>
            <IconSettings />
            <span>{t.settingsButtonLabel}</span>
          </button>

          <button
            type="button"
            className="toolbar-btn"
            onClick={onOpenGuide}
            title={t.helpButtonTitle}
          >
            <IconHelp />
            <span>{t.helpButtonLabel}</span>
          </button>

          <button
            type="button"
            className="btn-primary"
            onClick={onOpenCreate}
            disabled={isBusy}
          >
            <IconPlus />
            <span>{t.newSpaceButton}</span>
          </button>
        </div>
      </nav>
    </header>
  );
}

