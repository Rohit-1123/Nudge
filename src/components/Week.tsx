import type { DaySecs } from "../lib/api";
import { day, duration, iso, parse, show } from "../lib/format";

/** Seven days as bars, ending today unless `from` says where to start. Small enough not to need the chart library. */
export function Week({ data, from }: { data: DaySecs[]; from?: string }) {
  const today = day();
  const start = parse(from ?? day(-6));
  const days = Array.from({ length: 7 }, (_, i) => {
    const d = iso(new Date(start.getFullYear(), start.getMonth(), start.getDate() + i));
    return { d, secs: data.find((x) => x.day === d)?.secs ?? 0 };
  });
  const max = Math.max(...days.map((x) => x.secs), 1);
  return (
    <ol className="grid h-44 grid-cols-7 gap-2">
      {days.map(({ d, secs }) => (
        <li key={d} className="flex min-w-0 flex-col items-center gap-1.5 text-sm">
          <span className="num text-xs leading-5 whitespace-nowrap text-muted">{secs ? duration(secs) : ""}</span>
          <span className="flex w-full max-w-10 flex-1 items-end">
            <span className={`w-full rounded-md ${secs ? (d === today ? "bg-accent" : "bg-field") : "bg-sunken"}`} style={{ height: secs ? `${Math.max(6, (secs / max) * 100)}%` : 4 }} />
          </span>
          <span className={d === today ? "font-medium" : "text-muted"}>{d === today ? "Today" : show(parse(d), { weekday: "short" })}</span>
        </li>
      ))}
    </ol>
  );
}
