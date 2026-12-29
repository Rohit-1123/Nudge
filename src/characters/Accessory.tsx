/** Drawn over the character, inside the group that moves with its head. */
export function Accessory({ id }: { id: string }) {
  switch (id) {
    case "scarf":
      return (
        <>
          <path d="M112 118l10 34 15-5-9-32Z" fill="var(--cloth-2)" />
          <path d="M62 108c22 14 54 14 76 0l4 12c-26 16-58 16-84 0Z" fill="var(--cloth)" />
        </>
      );
    case "bow":
      return (
        <>
          <path d="M98 124 76 113v22ZM102 124l22-11v22Z" fill="var(--cloth)" stroke="var(--cloth)" strokeWidth="4" strokeLinejoin="round" />
          <circle cx="100" cy="124" r="5.5" fill="var(--cloth-2)" />
        </>
      );
    case "glasses":
      return (
        <g fill="none" stroke="var(--line)" strokeWidth="3.4">
          <circle cx="77" cy="78" r="15" />
          <circle cx="123" cy="78" r="15" />
          <path d="M92 76q8 -5 16 0" />
        </g>
      );
    case "headphones":
      return (
        <>
          <path d="M50 78c0-62 100-62 100 0" fill="none" stroke="var(--line)" strokeWidth="7" strokeLinecap="round" />
          <rect x="40" y="66" width="17" height="32" rx="8" fill="var(--cloth)" />
          <rect x="143" y="66" width="17" height="32" rx="8" fill="var(--cloth)" />
        </>
      );
    case "crown":
      return (
        <path d="M80 38 76 14l14 10 10-15 10 15 14-10-4 24Z" fill="var(--metal)" stroke="var(--metal)" strokeWidth="4" strokeLinejoin="round" />
      );
    default:
      return null;
  }
}
