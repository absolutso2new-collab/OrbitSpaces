import type { UiMessages } from "../../i18n.ts";
import { Spinner } from "../../icons.tsx";
import type { BusyAction, SpaceView } from "../../types.ts";

interface SwitchAccountModalProps {
  target: SpaceView;
  modalError: string | null;
  busyAction: BusyAction | null;
  isBusy: boolean;
  t: UiMessages;
  onConfirm: (closeFirst: boolean) => void;
  onDismiss: () => void;
}

export function SwitchAccountModal({
  target,
  modalError,
  busyAction,
  isBusy,
  t,
  onConfirm,
  onDismiss,
}: SwitchAccountModalProps) {
  return (
    <div className="modal-backdrop" onClick={onDismiss}>
      <div className="modal-dialog modal-sm" onClick={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <h2>{t.switchModalTitle(target.name)}</h2>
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
          {target.running && (
            <div className="inline-banner warn">
              <span>{t.switchModalRunningNote}</span>
            </div>
          )}
          {modalError && (
            <div className="inline-banner error">
              <span>{modalError}</span>
            </div>
          )}
          <p className="modal-copy">
            {t.switchModalBodyBeforeName(target.account.email)}
            <strong>{target.name}</strong>
            {t.switchModalBodyAfterName}
          </p>
        </div>

        <div className="modal-actions">
          <button type="button" className="btn-secondary" onClick={onDismiss} disabled={isBusy}>
            {t.cancelButton}
          </button>
          <button
            type="button"
            className="btn-primary"
            onClick={() => onConfirm(target.running)}
            disabled={isBusy}
          >
            {busyAction?.kind === "close-switch" ? (
              <>
                <Spinner />
                <span>{t.busyClosingAndSigningOut}</span>
              </>
            ) : busyAction?.kind === "switch" ? (
              <>
                <Spinner />
                <span>{t.busySigningOut}</span>
              </>
            ) : (
              <span>{target.running ? t.closeAndSignOutButton : t.signOutSpaceButton}</span>
            )}
          </button>
        </div>
      </div>
    </div>
  );
}

interface DeleteSpaceModalProps {
  target: SpaceView;
  modalError: string | null;
  busyAction: BusyAction | null;
  isBusy: boolean;
  t: UiMessages;
  onConfirm: (closeFirst: boolean) => void;
  onDismiss: () => void;
}

export function DeleteSpaceModal({
  target,
  modalError,
  busyAction,
  isBusy,
  t,
  onConfirm,
  onDismiss,
}: DeleteSpaceModalProps) {
  return (
    <div className="modal-backdrop" onClick={onDismiss}>
      <div className="modal-dialog modal-sm" onClick={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <h2>{t.deleteModalTitle(target.name)}</h2>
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
          {target.running && (
            <div className="inline-banner warn">
              <span>{t.deleteModalRunningNote}</span>
            </div>
          )}
          {modalError && (
            <div className="inline-banner error">
              <span>{modalError}</span>
            </div>
          )}
          <p className="modal-copy">{t.deleteModalBody}</p>
        </div>

        <div className="modal-actions">
          <button type="button" className="btn-secondary" onClick={onDismiss} disabled={isBusy}>
            {t.cancelButton}
          </button>
          <button
            type="button"
            className="btn-danger"
            onClick={() => onConfirm(target.running)}
            disabled={isBusy}
          >
            {busyAction?.kind === "close-delete" ? (
              <>
                <Spinner />
                <span>{t.busyClosingAndDeleting}</span>
              </>
            ) : busyAction?.kind === "delete" ? (
              <>
                <Spinner />
                <span>{t.busyDeleting}</span>
              </>
            ) : (
              <span>{target.running ? t.closeAndDeleteButton : t.deleteSpaceButton}</span>
            )}
          </button>
        </div>
      </div>
    </div>
  );
}
