import type { Mood } from "./index";

/** Both eyes for a mood. `x` is the distance from the centre line. */
export function Eyes({ mood, x, y }: { mood: Mood; x: number; y: number }) {
  const both = (draw: (cx: number, side: number) => React.ReactNode) => (
    <>
      {draw(100 - x, -1)}
      {draw(100 + x, 1)}
    </>
  );
  const stroke = { fill: "none", stroke: "var(--line)", strokeWidth: 3.6, strokeLinecap: "round" as const };

  if (mood === "sleep") return both((cx) => <path key={cx} d={`M${cx - 8} ${y} q8 7 16 0`} {...stroke} />);
  if (mood === "happy" || mood === "celebrate")
    return both((cx) => <path key={cx} d={`M${cx - 8} ${y + 3} q8 -11 16 0`} {...stroke} />);
  if (mood === "annoyed")
    return both((cx, side) => (
      <g key={cx}>
        <path d={`M${cx - 7} ${y} a7 7 0 0 0 14 0 z`} fill="var(--line)" />
        <path d={`M${cx - 10 * side} ${y - 5} L${cx + 10 * side} ${y - 10}`} {...stroke} />
      </g>
    ));
  return (
    <g className="c-blink" style={{ transformOrigin: `100px ${y}px` }}>
      <g className="c-gaze">
        {both((cx) => (
          <g key={cx}>
            <ellipse cx={cx} cy={y} rx="6.4" ry="8" fill="var(--line)" />
            <circle cx={cx + 2} cy={y - 3} r="2.1" fill="var(--shine)" />
          </g>
        ))}
      </g>
    </g>
  );
}
