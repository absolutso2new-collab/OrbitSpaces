import type { CSSProperties } from "react";
import type { UiMessages } from "../i18n.ts";
import {
  IconArrowUpRight,
  IconMore,
  IconShortcut,
  IconSparkles,
  SpaceBadgeIcon,
  Spinner,
} from "../icons.tsx";
import type { BusyKind, SpaceView } from "../types.ts";

interface SpaceCardProps {
  space: SpaceView;
  spaceBusy: BusyKind | null;
  isBusy: boolean;
  menuOpen: boolean;
  t: UiMessages;
  onToggleMenu: () => void;
  onLaunch: (space: SpaceView) => void;
  onFocus: (space: SpaceView) => void;
  onStop: (space: SpaceView) => void;
  onEdit: (space: SpaceView) => void;
  onToggleShortcut: (space: SpaceView) => void;
  onOpenFolder: (spaceId: string) => void;
  onRequestSwitchAccount: (spaceId: string) => void;
  onRepair: (space: SpaceView) => void;
  onRequestDelete: (spaceId: string) => void;
}

export function SpaceCard({
  space,
  spaceBusy,
  isBusy,
  menuOpen,
  t,
  onToggleMenu,
  onLaunch,
  onFocus,
  onStop,
  onEdit,
  onToggleShortcut,
  onOpenFolder,
  onRequestSwitchAccount,
  onRepair,
  onRequestDelete,
}: SpaceCardProps) {
  const duplicateOwnerLabel = space.duplicateAccount
    ? space.duplicateAccount.kind === "primary"
      ? t.primaryTitle
      : space.duplicateAccount.name
    : null;
  const cardStyle = { "--space-accent": space.badgeColor } as CSSProperties;

  return (
    <article
      className={menuOpen ? "surface-card space-card menu-open" : "surface-card space-card"}
      style={cardStyle}
    >
      <div className="space-top">
        <div className="space-identity">
          <SpaceBadgeIcon badgeColor={space.badgeColor} surfaceColor={space.hubSurfaceColor} />
          <div className="space-title-col">
            <h3 className="space-name" title={space.name}>
              {space.name}
            </h3>
            <div className="space-account">
              {space.account.email ? (
                <>
                  <span className="account-email" title={space.account.email}>
                    {space.account.email}
                  </span>
                  {space.account.tokenExpired && (
                    <span className="tag-warn">{t.accountSignInAgainTag}</span>
                  )}
                </>
              ) : space.account.signedIn ? (
                <>
                  <span className="account-email">{t.accountSignedInGeneric}</span>
                  {space.account.tokenExpired && (
                    <span className="tag-warn">{t.accountSignInAgainTag}</span>
                  )}
                </>
              ) : (
                <span className="account-placeholder">{t.accountFirstLaunchPlaceholder}</span>
              )}
            </div>
          </div>
        </div>

        <span className={space.running ? "state-pill live tabular" : "state-pill idle tabular"}>
          {space.running ? t.spaceRunningState(space.ramMb) : t.spaceReadyState}
        </span>
      </div>

      {duplicateOwnerLabel && (
        <div className="duplicate-alert">
          <span>
            {t.duplicateQuotaPrefix}
            <strong>{duplicateOwnerLabel}</strong>
            {t.duplicateQuotaSuffix}
          </span>
          <button
            type="button"
            className="duplicate-action"
            onClick={() => onRequestSwitchAccount(space.id)}
            disabled={isBusy}
          >
            {t.switchAccountButton}
          </button>
        </div>
      )}

      <div className="space-meta-tags">
        <span
          className={space.hasDesktopShortcut ? "meta-tag active" : "meta-tag muted"}
          title={space.hasDesktopShortcut ? space.shortcutName : undefined}
        >
          <IconShortcut />
          <span>{space.hasDesktopShortcut ? t.shortcutActivePill : t.noShortcutPill}</span>
        </span>

        <span className="meta-tag muted">
          <IconSparkles />
          <span>{space.shareSkillsAndPlugins ? t.skillsSharedPill : t.isolatedPluginsPill}</span>
        </span>
      </div>

      <div className="space-footer">
        <div className="space-primary-actions">
          {space.running ? (
            <>
              <button
                type="button"
                className="btn-primary btn-sm"
                onClick={() => onFocus(space)}
                disabled={isBusy}
              >
                {spaceBusy === "focus" ? (
                  <>
                    <Spinner />
                    <span>{t.busyFocusing}</span>
                  </>
                ) : (
                  <>
                    <span>{t.bringToFront}</span>
                    <IconArrowUpRight />
                  </>
                )}
              </button>
              <button
                type="button"
                className="btn-secondary btn-sm danger-hover"
                onClick={() => onStop(space)}
                disabled={isBusy}
              >
                {spaceBusy === "stop" ? (
                  <>
                    <Spinner />
                    <span>{t.busyClosing}</span>
                  </>
                ) : (
                  <span>{t.closeWindow}</span>
                )}
              </button>
            </>
          ) : (
            <button
              type="button"
              className="btn-primary btn-sm"
              onClick={() => onLaunch(space)}
              disabled={isBusy}
            >
              {spaceBusy === "launch" ? (
                <>
                  <Spinner />
                  <span>{t.busyLaunching}</span>
                </>
              ) : spaceBusy === "repair" ? (
                <>
                  <Spinner />
                  <span>{t.busyCleaning}</span>
                </>
              ) : (
                <>
                  <span>{t.launchAntigravity}</span>
                  <IconArrowUpRight />
                </>
              )}
            </button>
          )}
        </div>

        <div className="space-menu-wrap">
          <button
            type="button"
            className={menuOpen ? "btn-secondary btn-sm active" : "btn-secondary btn-sm"}
            onClick={onToggleMenu}
            disabled={isBusy}
            title={t.moreActionsLabel}
          >
            <IconMore />
            <span>{t.moreActionsLabel}</span>
          </button>

          {menuOpen && (
            <div className="space-menu-popover">
              <button type="button" className="menu-item" onClick={() => onEdit(space)}>
                {t.menuEditSpace}
              </button>
              <button
                type="button"
                className="menu-item"
                onClick={() => onToggleShortcut(space)}
              >
                {space.hasDesktopShortcut ? t.menuRemoveShortcut : t.menuAddShortcut}
              </button>
              <button
                type="button"
                className="menu-item"
                onClick={() => onOpenFolder(space.id)}
              >
                {t.menuOpenSpaceFolder}
              </button>
              {space.account.signedIn && (
                <button
                  type="button"
                  className="menu-item"
                  onClick={() => onRequestSwitchAccount(space.id)}
                >
                  {t.menuSwitchAccount}
                </button>
              )}
              <button
                type="button"
                className="menu-item"
                onClick={() => onRepair(space)}
                disabled={space.running}
              >
                {space.running ? t.menuClearCacheRunning : t.menuClearCache}
              </button>
              <div className="menu-divider" />
              <button
                type="button"
                className="menu-item danger"
                onClick={() => onRequestDelete(space.id)}
              >
                {t.menuDeleteSpace}
              </button>
            </div>
          )}
        </div>
      </div>
    </article>
  );
}
