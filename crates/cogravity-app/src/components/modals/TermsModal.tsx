import type { MouseEvent as ReactMouseEvent } from "react";
import { LANGUAGE_OPTIONS, type UiLanguage, type UiMessages } from "../../i18n.ts";
import { IconArrowUpRight, IconGitHub, Spinner } from "../../icons.tsx";

interface TermsModalProps {
  termsGateRequired: boolean;
  termsVersion: number;
  officialGithubUrl: string;
  uiLanguage: UiLanguage;
  termsChecked: boolean;
  acceptingTerms: boolean;
  gateErrorNotice: string | null;
  modalError: string | null;
  t: UiMessages;
  onSelectLanguage: (lang: UiLanguage) => void;
  onChangeTermsChecked: (checked: boolean) => void;
  onOpenOfficialGithub: (e: ReactMouseEvent<HTMLAnchorElement>) => void;
  onDecline: () => void;
  onAccept: () => void;
  onDismiss: () => void;
}

export function TermsModal({
  termsGateRequired,
  termsVersion,
  officialGithubUrl,
  uiLanguage,
  termsChecked,
  acceptingTerms,
  gateErrorNotice,
  modalError,
  t,
  onSelectLanguage,
  onChangeTermsChecked,
  onOpenOfficialGithub,
  onDecline,
  onAccept,
  onDismiss,
}: TermsModalProps) {
  return (
    <div className="modal-backdrop" onClick={termsGateRequired ? undefined : onDismiss}>
      <div className="modal-dialog modal-lg" onClick={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <div className="terms-head-title">
            <h2>{t.termsTitle}</h2>
            {!termsGateRequired && (
              <span className="terms-badge-accepted tabular">
                {t.termsAcceptedPill(termsVersion)}
              </span>
            )}
          </div>

          <div className="terms-header-tools">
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
            {!termsGateRequired && (
              <button
                type="button"
                className="modal-close"
                onClick={onDismiss}
                disabled={acceptingTerms}
                aria-label={t.closeModalAria}
              >
                ×
              </button>
            )}
          </div>
        </div>

        <div className="modal-body terms-body">
          {termsGateRequired && gateErrorNotice && (
            <div className="inline-banner error">
              <span>{gateErrorNotice}</span>
            </div>
          )}

          {modalError && (
            <div className="inline-banner error">
              <span>{modalError}</span>
            </div>
          )}

          <p className="modal-copy">
            {termsGateRequired ? t.termsIntro : t.termsIntroAccepted}
          </p>

          <div className="terms-summary-block">
            <strong>{t.termsSummaryTitle}</strong>
            <ul className="terms-summary-list">
              {t.termsSummaryBullets.map((item, idx) => (
                <li key={idx}>{item}</li>
              ))}
            </ul>
            <div className="terms-source-row">
              <a
                href={officialGithubUrl}
                target="_blank"
                rel="noopener noreferrer"
                className="terms-source-link"
                aria-label={t.officialGithubAria}
                title={officialGithubUrl}
                onClick={onOpenOfficialGithub}
                onAuxClick={(e) => {
                  if (e.button === 1) onOpenOfficialGithub(e);
                }}
              >
                <IconGitHub />
                <span>
                  {t.officialGithubLink}: {t.metaSourceValue}
                </span>
                <span className="credit-arrow" aria-hidden="true">
                  ↗
                </span>
              </a>
            </div>
          </div>

          <div className="terms-clauses-block">
            <h3 className="terms-clauses-heading">{t.termsFullClausesHeading}</h3>
            <div className="terms-clause">
              <strong>{t.termsSection1Title}</strong>
              <p>{t.termsSection1Body}</p>
            </div>
            <div className="terms-clause caution">
              <strong>{t.termsSection2Title}</strong>
              <p>{t.termsSection2Body}</p>
            </div>
            <div className="terms-clause">
              <strong>{t.termsSection3Title}</strong>
              <p>{t.termsSection3Body}</p>
            </div>
            <div className="terms-clause">
              <strong>{t.termsSection4Title}</strong>
              <p>{t.termsSection4Body}</p>
            </div>
          </div>
        </div>

        {termsGateRequired ? (
          <div className="modal-footer-stack">
            <label className="terms-agree-row">
              <input
                type="checkbox"
                checked={termsChecked}
                onChange={(e) => onChangeTermsChecked(e.target.checked)}
                disabled={acceptingTerms}
              />
              <span>{t.termsAgreeCheckboxLabel}</span>
            </label>

            <div className="modal-actions modal-actions-flush">
              <button
                type="button"
                className="btn-secondary danger-hover"
                onClick={onDecline}
                disabled={acceptingTerms}
              >
                {t.termsDeclineExitButton}
              </button>
              <button
                type="button"
                className="btn-primary"
                onClick={onAccept}
                disabled={!termsChecked || acceptingTerms}
              >
                {acceptingTerms ? (
                  <>
                    <Spinner />
                    <span>{t.termsAgreeContinueButton}</span>
                  </>
                ) : (
                  <>
                    <span>{t.termsAgreeContinueButton}</span>
                    <IconArrowUpRight />
                  </>
                )}
              </button>
            </div>
          </div>
        ) : (
          <div className="modal-actions">
            <button type="button" className="btn-primary" onClick={onDismiss}>
              {t.termsCloseButton}
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
