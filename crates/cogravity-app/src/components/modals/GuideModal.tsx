import type { MouseEvent as ReactMouseEvent } from "react";
import type { UiMessages } from "../../i18n.ts";

interface GuideModalProps {
  appVersion: string;
  creatorLinkedinUrl: string;
  officialGithubUrl: string;
  hasSpaces: boolean;
  modalError: string | null;
  isBusy: boolean;
  t: UiMessages;
  onOpenOfficialGithub: (e: ReactMouseEvent<HTMLAnchorElement>) => void;
  onOpenCreatorLinkedin: (e: ReactMouseEvent<HTMLAnchorElement>) => void;
  onShowWelcomeGuide: () => void;
  onDismiss: () => void;
}

export function GuideModal({
  appVersion,
  creatorLinkedinUrl,
  officialGithubUrl,
  hasSpaces,
  modalError,
  isBusy,
  t,
  onOpenOfficialGithub,
  onOpenCreatorLinkedin,
  onShowWelcomeGuide,
  onDismiss,
}: GuideModalProps) {
  return (
    <div className="modal-backdrop" onClick={onDismiss}>
      <div className="modal-dialog" onClick={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <h2>{t.guideModalTitle}</h2>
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

          <div className="guide-sections">
            <div className="guide-row">
              <strong>{t.guideItem1Title}</strong>
              <p>{t.guideItem1Body}</p>
            </div>
            <div className="guide-row">
              <strong>{t.guideItem2Title}</strong>
              <p>{t.guideItem2Body}</p>
            </div>
            <div className="guide-row">
              <strong>{t.guideItem3Title}</strong>
              <p>{t.guideItem3Body}</p>
            </div>
          </div>

          <div className="about-meta-grid">
            <span className="meta-key">{t.metaVersionLabel}</span>
            <code className="tabular">v{appVersion}</code>

            <span className="meta-key">{t.metaSourceLabel}</span>
            <div className="meta-creator-line">
              <code title={officialGithubUrl}>{t.metaSourceValue}</code>
              <a
                href={officialGithubUrl}
                target="_blank"
                rel="noopener noreferrer"
                className="btn-ghost meta-linkedin-link"
                aria-label={t.officialGithubAria}
                title={officialGithubUrl}
                onClick={onOpenOfficialGithub}
                onAuxClick={(e) => {
                  if (e.button === 1) onOpenOfficialGithub(e);
                }}
              >
                {t.verifyOnGithubAction} ↗
              </a>
            </div>

            <span className="meta-key">{t.metaCreatorLabel}</span>
            <div className="meta-creator-line">
              <code title={t.metaCreatorValue}>{t.metaCreatorValue}</code>
              <a
                href={creatorLinkedinUrl}
                target="_blank"
                rel="noopener noreferrer"
                className="btn-ghost meta-linkedin-link"
                aria-label={t.metaLinkedinAria}
                title={creatorLinkedinUrl}
                onClick={onOpenCreatorLinkedin}
                onAuxClick={(e) => {
                  if (e.button === 1) onOpenCreatorLinkedin(e);
                }}
              >
                {t.followLinkedinAction} ↗
              </a>
            </div>
          </div>

          <div className="about-security-block">
            <p className="about-security-note">{t.officialSourceSecurityNote}</p>
          </div>
        </div>

        <div className="modal-actions">
          {hasSpaces && (
            <button type="button" className="btn-secondary" onClick={onShowWelcomeGuide}>
              {t.showWelcomeGuide}
            </button>
          )}
          <button type="button" className="btn-primary" onClick={onDismiss}>
            {t.gotItButton}
          </button>
        </div>
      </div>
    </div>
  );
}
