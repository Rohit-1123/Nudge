import { Eyes } from "./Eyes";
import type { Mood } from "./index";

export function Cat({ mood }: { mood: Mood }) {
  return (
    <>
      <path className="c-tail" d="M136 176c34 6 46-22 33-42-7-11-3-20 5-22" fill="none" stroke="var(--fur-2)" strokeWidth="14" strokeLinecap="round" />
      <g className="c-body">
        <path d="M58 190c-7-46 13-82 42-82s49 36 42 82Z" fill="var(--fur)" />
        <path d="M82 190c-6-34 3-62 18-62s24 28 18 62Z" fill="var(--belly)" />
        <ellipse cx="80" cy="186" rx="15" ry="9" fill="var(--belly)" />
        <ellipse className="c-paw" cx="120" cy="186" rx="15" ry="9" fill="var(--belly)" />
        <path d="M76 183v5M83 183v5M117 183v5M124 183v5" stroke="var(--fur-2)" strokeWidth="2" strokeLinecap="round" />
      </g>
      <g className="c-head">
        <path d="M55 74 54 31c0-7 7-10 12-6l27 21ZM145 74l1-43c0-7-7-10-12-6l-27 21Z" fill="var(--fur)" />
        <path d="M63 56V39l15 12ZM137 56V39l-15 12Z" fill="var(--blush)" />
        <path d="M100 38c33 0 51 18 51 42s-21 38-51 38-51-14-51-38 18-42 51-42Z" fill="var(--fur)" />
        <path d="M100 40v14M89 42l2 10M111 42l-2 10" stroke="var(--fur-2)" strokeWidth="5" strokeLinecap="round" />
        <path d="M100 86c15 0 25 7 25 16s-11 15-25 15-25-6-25-15 10-16 25-16Z" fill="var(--belly)" />
        <Eyes mood={mood} x={22} y={78} />
        <path d="M95 91h10l-5 5.5Z" fill="var(--blush)" stroke="var(--blush)" strokeWidth="3" strokeLinejoin="round" />
        <path
          d={mood === "annoyed" ? "M92 106q8 -5 16 0" : "M100 97c0 7-9 8-12 3M100 97c0 7 9 8 12 3"}
          fill="none" stroke="var(--line)" strokeWidth="2.8" strokeLinecap="round"
        />
        <path d="M66 94 47 91M66 100l-18 3M134 94l19-3M134 100l18 3" stroke="var(--fur-2)" strokeWidth="2" strokeLinecap="round" />
      </g>
    </>
  );
}
