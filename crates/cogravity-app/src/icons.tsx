export function BrandMark() {
  return (
    <svg className="brand-mark" viewBox="0 0 36 36" fill="none" aria-hidden="true">
      <rect
        x="1.5"
        y="1.5"
        width="33"
        height="33"
        rx="9"
        fill="#111521"
        stroke="rgba(255,255,255,0.14)"
        strokeWidth="1"
      />
      <circle cx="18" cy="18" r="10.2" stroke="rgba(186,204,255,0.22)" strokeWidth="1" />
      <circle cx="14.2" cy="15.8" r="6" fill="url(#cg-indigo)" />
      <circle cx="22.4" cy="20.6" r="4.9" fill="url(#cg-emerald)" />
      <defs>
        <radialGradient
          id="cg-indigo"
          cx="0"
          cy="0"
          r="1"
          gradientUnits="userSpaceOnUse"
          gradientTransform="translate(12.2 13.4) rotate(48) scale(10.2)"
        >
          <stop stopColor="#A5B4FC" />
          <stop offset="1" stopColor="#4F46E5" />
        </radialGradient>
        <radialGradient
          id="cg-emerald"
          cx="0"
          cy="0"
          r="1"
          gradientUnits="userSpaceOnUse"
          gradientTransform="translate(20.6 18.6) rotate(48) scale(8.5)"
        >
          <stop stopColor="#6EE7B7" />
          <stop offset="1" stopColor="#059669" />
        </radialGradient>
      </defs>
    </svg>
  );
}

/** Miniature vector preview of CoGravity's color-badged Desktop shortcut icon. */
export function SpaceBadgeIcon({
  badgeColor,
  surfaceColor,
  size = "md",
}: {
  badgeColor: string;
  surfaceColor: string;
  size?: "sm" | "md";
}) {
  const px = size === "sm" ? 22 : 34;
  return (
    <svg
      className="space-badge-icon"
      width={px}
      height={px}
      viewBox="0 0 36 36"
      fill="none"
      aria-hidden="true"
    >
      <rect
        x="1.5"
        y="1.5"
        width="33"
        height="33"
        rx="9"
        fill={surfaceColor}
        stroke="rgba(255,255,255,0.14)"
        strokeWidth="1.2"
      />
      <path
        d="M12.2 22.8L17.9 10.6L23.6 22.8"
        stroke="rgba(243,245,250,0.88)"
        strokeWidth="2.1"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M14.4 19.2H21.4"
        stroke="rgba(243,245,250,0.6)"
        strokeWidth="1.7"
        strokeLinecap="round"
      />
      <circle cx="27.2" cy="27.2" r="6.2" fill="#0b0d12" />
      <circle cx="27.2" cy="27.2" r="4.5" fill={badgeColor} />
    </svg>
  );
}

export function IconPlus() {
  return (
    <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
      <path
        d="M8 3.25V12.75M3.25 8H12.75"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function IconArrowUpRight() {
  return (
    <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
      <path
        d="M4.75 11.25L11.25 4.75M6 4.75H11.25V10"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function IconCheck() {
  return (
    <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
      <path
        d="M3.5 8.4L6.6 11.4L12.5 4.8"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function IconShortcut() {
  return (
    <svg width="13" height="13" viewBox="0 0 16 16" fill="none" aria-hidden="true">
      <rect
        x="2.25"
        y="2.25"
        width="11.5"
        height="11.5"
        rx="2.8"
        stroke="currentColor"
        strokeWidth="1.35"
      />
      <path
        d="M6 10L10 6M7 6H10V9"
        stroke="currentColor"
        strokeWidth="1.35"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function IconSparkles() {
  return (
    <svg width="13" height="13" viewBox="0 0 16 16" fill="none" aria-hidden="true">
      <path
        d="M8 2.25L9.35 6.65L13.75 8L9.35 9.35L8 13.75L6.65 9.35L2.25 8L6.65 6.65L8 2.25Z"
        stroke="currentColor"
        strokeWidth="1.3"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function IconSettings() {
  return (
    <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
      <path
        d="M2.5 4.5H13.5M2.5 11.5H13.5"
        stroke="currentColor"
        strokeWidth="1.4"
        strokeLinecap="round"
      />
      <circle cx="5.5" cy="4.5" r="1.75" fill="#0f1219" stroke="currentColor" strokeWidth="1.4" />
      <circle cx="10.5" cy="11.5" r="1.75" fill="#0f1219" stroke="currentColor" strokeWidth="1.4" />
    </svg>
  );
}

export function IconHelp() {
  return (
    <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
      <circle cx="8" cy="8" r="6" stroke="currentColor" strokeWidth="1.35" />
      <path
        d="M6.4 6.2C6.55 5.35 7.22 4.8 8.05 4.8C8.96 4.8 9.65 5.42 9.65 6.24C9.65 7.05 9.05 7.45 8.45 7.82C8.08 8.05 7.95 8.32 7.95 8.85"
        stroke="currentColor"
        strokeWidth="1.35"
        strokeLinecap="round"
      />
      <circle cx="8" cy="11.1" r="0.75" fill="currentColor" />
    </svg>
  );
}

export function IconMore() {
  return (
    <svg width="15" height="15" viewBox="0 0 16 16" fill="none" aria-hidden="true">
      <circle cx="3.5" cy="8" r="1.2" fill="currentColor" />
      <circle cx="8" cy="8" r="1.2" fill="currentColor" />
      <circle cx="12.5" cy="8" r="1.2" fill="currentColor" />
    </svg>
  );
}

export function IconFolder() {
  return (
    <svg width="13" height="13" viewBox="0 0 16 16" fill="none" aria-hidden="true">
      <path
        d="M2.25 4.25C2.25 3.56 2.81 3 3.5 3H6.3L7.55 4.5H12.5C13.19 4.5 13.75 5.06 13.75 5.75V11.75C13.75 12.44 13.19 13 12.5 13H3.5C2.81 13 2.25 12.44 2.25 11.75V4.25Z"
        stroke="currentColor"
        strokeWidth="1.3"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function IconCopy() {
  return (
    <svg width="13" height="13" viewBox="0 0 16 16" fill="none" aria-hidden="true">
      <rect
        x="5.5"
        y="5.5"
        width="8"
        height="8"
        rx="1.8"
        stroke="currentColor"
        strokeWidth="1.3"
      />
      <path
        d="M10.5 5.5V3.8C10.5 3.08 9.92 2.5 9.2 2.5H3.8C3.08 2.5 2.5 3.08 2.5 3.8V9.2C2.5 9.92 3.08 10.5 3.8 10.5H5.5"
        stroke="currentColor"
        strokeWidth="1.3"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function IconLinkedIn() {
  return (
    <svg
      className="linkedin-icon"
      width="13"
      height="13"
      viewBox="0 0 16 16"
      fill="none"
      aria-hidden="true"
    >
      <rect
        x="1.25"
        y="1.25"
        width="13.5"
        height="13.5"
        rx="3"
        stroke="currentColor"
        strokeWidth="1.35"
      />
      <circle cx="5.2" cy="5.1" r="0.95" fill="currentColor" />
      <path d="M5.2 7.1V11.35" stroke="currentColor" strokeWidth="1.4" strokeLinecap="round" />
      <path d="M7.85 11.35V7.1" stroke="currentColor" strokeWidth="1.4" strokeLinecap="round" />
      <path
        d="M7.85 8.55C7.85 7.6 8.55 7.05 9.45 7.05C10.35 7.05 11 7.62 11 8.65V11.35"
        stroke="currentColor"
        strokeWidth="1.4"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function IconGitHub() {
  return (
    <svg
      className="github-icon"
      width="13"
      height="13"
      viewBox="0 0 16 16"
      fill="currentColor"
      aria-hidden="true"
    >
      <path d="M8 0.5C3.86 0.5 0.5 3.86 0.5 8c0 3.31 2.15 6.12 5.13 7.11.38.07.52-.16.52-.36 0-.18-.01-.77-.01-1.4-2.09.45-2.53-.89-2.53-.89-.34-.87-.83-1.1-.83-1.1-.68-.46.05-.45.05-.45.75.05 1.15.77 1.15.77.67 1.14 1.75.81 2.18.62.07-.48.26-.81.47-1-1.67-.19-3.42-.83-3.42-3.71 0-.82.29-1.49.77-2.01-.08-.19-.33-.96.07-1.99 0 0 .63-.2 2.06.77a7.17 7.17 0 0 1 3.76 0c1.43-.97 2.06-.77 2.06-.77.4 1.03.15 1.8.07 1.99.48.52.77 1.19.77 2.01 0 2.89-1.76 3.52-3.43 3.71.27.23.51.69.51 1.39 0 1-.01 1.81-.01 2.06 0 .2.14.43.52.36A7.502 7.502 0 0 0 15.5 8C15.5 3.86 12.14 0.5 8 0.5Z" />
    </svg>
  );
}

export function Spinner() {
  return <span className="inline-spinner" aria-hidden="true" />;
}
