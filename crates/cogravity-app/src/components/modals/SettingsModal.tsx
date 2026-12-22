import { useEffect, useState } from "react";
import { LANGUAGE_OPTIONS, type UiLanguage, type UiMessages } from "../../i18n.ts";
import { IconCopy, IconFolder } from "../../icons.tsx";
import type { ProxyCheckReport, ProxyConfig } from "../../types.ts";

interface SettingsModalProps {
  uiLanguage: UiLanguage;
  portableMode: boolean;
  antigravityPath: string | null;
  spacesRoot: string;
  globalProxy: ProxyConfig;
  proxyReport: ProxyCheckReport | null;
  checkingProxy: boolean;
  termsVersion: number;
  modalError: string | null;
  isBusy: boolean;
  t: UiMessages;
  onSelectLanguage: (lang: UiLanguage) => void;
  onSaveProxy: (enabled: boolean, url: string) => void;
  onCheckProxy: () => void;
  onLocateAntigravity: () => void;
  onOpenSpacesRoot: () => void;
  onCopySpacesRoot: () => void;
  onOpenTerms: () => void;
  onDismiss: () => void;
}

export function SettingsModal({
  uiLanguage,
  portableMode,
  antigravityPath,
  spacesRoot,
  globalProxy,
  proxyReport,
  checkingProxy,
  termsVersion,
  modalError,
  isBusy,
  t,
  onSelectLanguage,
  onSaveProxy,
  onCheckProxy,
  onLocateAntigravity,
  onOpenSpacesRoot,
  onCopySpacesRoot,
  onOpenTerms,
  onDismiss,
}: SettingsModalProps) {
  const [proxyEnabled, setProxyEnabled] = useState(globalProxy.enabled);
  const [proxyUrl, setProxyUrl] = useState(globalProxy.url);

  useEffect(() => {
    setProxyEnabled(globalProxy.enabled);
    setProxyUrl(globalProxy.url);
  }, [globalProxy.enabled, globalProxy.url]);
  return (
    <div className="modal-backdrop" onClick={onDismiss}>
      <div className="modal-dialog" onClick={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <h2>{t.settingsModalTitle}</h2>
          <button
            type="button"
            className="modal-close"
            onClick={onDismiss}
            disabled={isBusy}
            aria-label={t.closeModalAria}
          >
            ×
          </button>
        </div>

        <div className="modal-body">
          {modalError && (
            <div className="inline-banner error">
              <span>{modalError}</span>
            </div>
          )}

          <div className="settings-list">
            <div className="settings-row">
              <span className="settings-label">{t.settingsLanguageLabel}</span>
              <div className="settings-value-wrap">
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
              </div>
            </div>

            <div className="settings-row">
              <span className="settings-label">{t.metaModeLabel}</span>
              <div className="settings-value-wrap">
                <code className="settings-code">
                  {portableMode ? t.metaModePortable : t.metaModeInstalled}
                </code>
              </div>
            </div>

            <div className="settings-row">
              <span className="settings-label">{t.metaAntigravityLabel}</span>
              <div className="settings-value-wrap">
                <code
                  className="settings-code"
                  title={antigravityPath ?? t.metaNotDetectedYet}
                >
                  {antigravityPath ?? t.metaNotDetectedYet}
                </code>
                <button
                  type="button"
                  className="btn-secondary btn-xs"
                  onClick={onLocateAntigravity}
                >
                  {t.metaChangeButton}
                </button>
              </div>
            </div>

            <div className="settings-row">
              <span className="settings-label">{t.metaSpacesFolderLabel}</span>
              <div className="settings-value-wrap">
                <code className="settings-code" title={spacesRoot || t.metaNotDetectedYet}>
                  {spacesRoot || t.metaNotDetectedYet}
                </code>
                <div className="settings-btn-group">
                  <button
                    type="button"
                    className="btn-secondary btn-xs"
                    onClick={onOpenSpacesRoot}
                  >
                    <IconFolder />
                    <span>{t.settingsOpenFolderButton}</span>
                  </button>
                  {spacesRoot && (
                    <button
                      type="button"
                      className="btn-secondary btn-xs"
                      onClick={onCopySpacesRoot}
                    >
                      <IconCopy />
                      <span>{t.settingsCopyPathButton}</span>
                    </button>
                  )}
                </div>
              </div>
            </div>

            <div className="settings-row">
              <span className="settings-label">{t.settingsProxyLabel}</span>
              <div className="settings-value-wrap">
                <input
                  type="text"
                  className="text-input"
                  style={{ flex: "1 1 210px", minWidth: 0, padding: "5px 9px", fontSize: "12px" }}
                  value={proxyUrl}
                  placeholder={t.settingsProxyPlaceholder}
                  onChange={(e) => setProxyUrl(e.target.value)}
                  disabled={isBusy}
                />
                <div className="settings-btn-group">
                  <label style={{ display: "inline-flex", alignItems: "center", gap: 5, fontSize: 12, cursor: "pointer" }}>
                    <input
                      type="checkbox"
                      checked={proxyEnabled}
                      onChange={(e) => setProxyEnabled(e.target.checked)}
                      disabled={isBusy}
                    />
                    <span>{t.settingsProxyEnableLabel}</span>
                  </label>
                  <button
                    type="button"
                    className="btn-secondary btn-xs"
                    onClick={() => onSaveProxy(proxyEnabled, proxyUrl)}
                    disabled={isBusy}
                  >
                    {t.settingsProxySaveButton}
                  </button>
                  <button
                    type="button"
                    className="btn-secondary btn-xs"
                    onClick={onCheckProxy}
                    disabled={isBusy || checkingProxy || !globalProxy.enabled}
                  >
                    {checkingProxy ? t.settingsProxyCheckingLabel : t.settingsProxyCheckButton}
                  </button>
                </div>
                {proxyReport && (
                  <div style={{ width: "100%", fontSize: "11px", color: proxyReport.passed === proxyReport.total && !proxyReport.spamBlocked ? "var(--emerald)" : "var(--amber)", marginTop: 4 }}>
                    IP: {proxyReport.externalIp ?? "?"} | Google AI: {proxyReport.passed}/{proxyReport.total} ({proxyReport.latencyMs} ms)
                  </div>
                )}
              </div>
            </div>

            <div className="settings-row">
              <span className="settings-label">{t.settingsLegalLabel}</span>
              <div className="settings-value-wrap">
                <span className="terms-badge-accepted tabular">
                  {t.termsAcceptedPill(termsVersion)}
                </span>
                <button type="button" className="btn-secondary btn-xs" onClick={onOpenTerms}>
                  {t.viewTermsButton}
                </button>
              </div>
            </div>
          </div>
        </div>

        <div className="modal-actions">
          <button type="button" className="btn-primary" onClick={onDismiss}>
            {t.gotItButton}
          </button>
        </div>
      </div>
    </div>
  );
}
