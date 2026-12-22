import type { FormEvent } from "react";
import type { UiMessages } from "../../i18n.ts";
import { IconArrowUpRight, IconCheck, SpaceBadgeIcon, Spinner } from "../../icons.tsx";
import type { BusyAction, SpaceThemePreset } from "../../types.ts";

interface SpaceEditorModalProps {
  editorMode: "create" | "edit";
  editingRunning: boolean;
  formName: string;
  formThemeId: string;
  formShortcut: boolean;
  formShareSkills: boolean;
  trimmedFormName: string;
  duplicateNameConflict: boolean;
  themes: SpaceThemePreset[];
  modalError: string | null;
  busyAction: BusyAction | null;
  isBusy: boolean;
  t: UiMessages;
  onChangeName: (name: string) => void;
  onChangeThemeId: (themeId: string) => void;
  onChangeShortcut: (enabled: boolean) => void;
  onChangeShareSkills: (enabled: boolean) => void;
  onSubmitForm: (e: FormEvent) => void;
  onCreateOnly: () => void;
  onDismiss: () => void;
}

export function SpaceEditorModal({
  editorMode,
  editingRunning,
  formName,
  formThemeId,
  formShortcut,
  formShareSkills,
  trimmedFormName,
  duplicateNameConflict,
  themes,
  modalError,
  busyAction,
  isBusy,
  t,
  onChangeName,
  onChangeThemeId,
  onChangeShortcut,
  onChangeShareSkills,
  onSubmitForm,
  onCreateOnly,
  onDismiss,
}: SpaceEditorModalProps) {
  return (
    <div className="modal-backdrop" onClick={onDismiss}>
      <form
        className="modal-dialog"
        onSubmit={onSubmitForm}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="modal-head">
          <h2>{editorMode === "create" ? t.createModalTitle : t.editModalTitle}</h2>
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

          <div className="field-group">
            <label className="field-label" htmlFor="space-name-input">
              {t.spaceNameLabel}
            </label>
            <input
              id="space-name-input"
              type="text"
              className={duplicateNameConflict ? "text-input invalid" : "text-input"}
              value={formName}
              maxLength={48}
              onChange={(e) => onChangeName(e.target.value)}
              placeholder={t.spaceNamePlaceholder}
              required
            />
            {duplicateNameConflict && (
              <span className="field-error">{t.duplicateSpaceNameError}</span>
            )}
            {editorMode === "edit" && editingRunning && (
              <span className="field-hint">{t.editRunningSpaceHint}</span>
            )}
          </div>

          <div className="field-group">
            <span className="field-label">{t.windowTintLabel}</span>
            <div className="swatch-grid">
              {themes.map((theme) => (
                <button
                  key={theme.id}
                  type="button"
                  className={formThemeId === theme.id ? "swatch-btn selected" : "swatch-btn"}
                  onClick={() => onChangeThemeId(theme.id)}
                >
                  <SpaceBadgeIcon
                    badgeColor={theme.badgeColor}
                    surfaceColor={theme.hubSurfaceColor}
                    size="sm"
                  />
                  <span>{t.themeLabels[theme.id] ?? theme.label}</span>
                </button>
              ))}
            </div>
          </div>

          <div className="toggle-stack">
            <label className="toggle-row">
              <input
                type="checkbox"
                checked={formShortcut}
                onChange={(e) => onChangeShortcut(e.target.checked)}
              />
              <div>
                <strong>{t.toggleShortcutTitle}</strong>
                <span>{t.toggleShortcutDesc}</span>
              </div>
            </label>

            <label className="toggle-row">
              <input
                type="checkbox"
                checked={formShareSkills}
                onChange={(e) => onChangeShareSkills(e.target.checked)}
              />
              <div>
                <strong>{t.toggleSkillsTitle}</strong>
                <span>{t.toggleSkillsDesc}</span>
              </div>
            </label>
          </div>
        </div>

        <div className="modal-actions">
          <button
            type="button"
            className="btn-secondary"
            onClick={onDismiss}
            disabled={isBusy}
          >
            {t.cancelButton}
          </button>
          {editorMode === "create" ? (
            <>
              <button
                type="button"
                className="btn-secondary"
                onClick={onCreateOnly}
                disabled={isBusy || !trimmedFormName || duplicateNameConflict}
              >
                {busyAction?.kind === "create-only" ? (
                  <>
                    <Spinner />
                    <span>{t.busyCreating}</span>
                  </>
                ) : (
                  <span>{t.createOnlyButton}</span>
                )}
              </button>
              <button
                type="submit"
                className="btn-primary"
                disabled={isBusy || !trimmedFormName || duplicateNameConflict}
              >
                {busyAction?.kind === "create-launch" ? (
                  <>
                    <Spinner />
                    <span>{t.busyCreating}</span>
                  </>
                ) : (
                  <>
                    <span>{t.createAndLaunchButton}</span>
                    <IconArrowUpRight />
                  </>
                )}
              </button>
            </>
          ) : (
            <button
              type="submit"
              className="btn-primary"
              disabled={isBusy || !trimmedFormName || duplicateNameConflict}
            >
              {busyAction?.kind === "save" ? (
                <>
                  <Spinner />
                  <span>{t.busySaving}</span>
                </>
              ) : (
                <>
                  <IconCheck />
                  <span>{t.saveChangesButton}</span>
                </>
              )}
            </button>
          )}
        </div>
      </form>
    </div>
  );
}
