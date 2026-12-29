import { Eyes } from "./Eyes";
import type { Mood } from "./index";

export function Dog({ mood }: { mood: Mood }) {
  const glad = mood === "happy" || mood === "celebrate";
  return (
    <>
      <path className="c-tail c-wag" d="M138 172c18-2 30-14 31-34" fill="none" stroke="var(--fur)" strokeWidth="16" strokeLinecap="round" />
      <g className="c-body">
        <path d="M54 190c-5-46 15-80 46-80s51 34 46 80Z" fill="var(--fur)" />
        <path d="M80 190c-5-34 4-60 20-60s25 26 20 60Z" fill="var(--belly)" />
        <ellipse cx="78" cy="185" rx="17" ry="10" fill="var(--belly)" />
        <ellipse className="c-paw" cx="122" cy="185" rx="17" ry="10" fill="var(--belly)" />
        <path d="M74 182v5M82 182v5M118 182v5M126 182v5" stroke="var(--fur-2)" strokeWidth="2" strokeLinecap="round" />
      </g>
      <g className="c-head">
        <path d="M100 34c31 0 47 19 47 44s-19 42-47 42-47-17-47-42 16-44 47-44Z" fill="var(--fur)" />
        <path d="M64 45c-19-6-31 9-31 34 0 18 7 31 16 31 12 0 17-19 17-37ZM136 45c19-6 31 9 31 34 0 18-7 31-16 31-12 0-17-19-17-37Z" fill="var(--fur-2)" />
        <path d="M100 36c8 14 10 28 12 40 3 14 15 16 15 27 0 10-12 16-27 16s-27-6-27-16c0-11 12-13 15-27 2-12 4-26 12-40Z" fill="var(--belly)" />
        <Eyes mood={mood} x={23} y={76} />
        {glad && <path d="M92 105h16v7a8 8 0 0 1-16 0Z" fill="var(--blush)" />}
        <path d="M89 88c0-5 5-7 11-7s11 2 11 7-6 9-11 9-11-4-11-9Z" fill="var(--line)" />
        <path
          d={mood === "annoyed" ? "M91 107q9 -5 18 0" : "M100 97v4c0 6-10 7-14 2M100 101c0 6 10 7 14 2"}
          fill="none" stroke="var(--line)" strokeWidth="2.8" strokeLinecap="round"
        />
      </g>
    </>
  );
}
