import type { DaySecs } from "../lib/api";
import { day, duration, parse, show } from "../lib/format";

/** The last seven days as bars. Small enough not to need the chart library. */
export function Week({ data }: { data: DaySecs[] }) {
  const days = Array.from({ length: 7 }, (_, i) => {
    const d = day(i - 6);
    return { d, secs: data.find((x) => x.day === d)?.secs ?? 0 };
  });
  const max = Math.max(...days.map((x) => x.secs), 1);
  return (
    <ol className="grid h-44 grid-cols-7 gap-2">
      {days.map(({ d, secs }, i) => (
        <li key={d} className="flex min-w-0 flex-col items-center gap-1.5 text-sm">
          <span className="num text-xs leading-5 whitespace-nowrap text-muted">{secs ? duration(secs) : ""}</span>
          <span className="flex w-full max-w-10 flex-1 items-end">
            <span className={`w-full rounded-md ${secs ? (i === 6 ? "bg-accent" : "bg-field") : "bg-sunken"}`} style={{ height: secs ? `${Math.max(6, (secs / max) * 100)}%` : 4 }} />
          </span>
          <span className={i === 6 ? "font-medium" : "text-muted"}>{i === 6 ? "Today" : show(parse(d), { weekday: "short" })}</span>
        </li>
      ))}
    </ol>
  );
}
