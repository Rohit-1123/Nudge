import { useMemo, useState } from "react";
import { Bar as Column, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { Bar, Choice, Loaded, Page, Panel } from "../components/ui";
import { api, type Analytics as Data, type DaySecs } from "../lib/api";
import { day, duration, iso, KINDS, parse, plural, show, time } from "../lib/format";
import { useQuery } from "../lib/store";

type Range = "day" | "week" | "month" | "custom";

export default function Analytics() {
  const [range, setRange] = useState<Range>("week");
  const [custom, setCustom] = useState({ from: day(-13), to: day() });
  const from = range === "custom" ? custom.from : day({ day: 0, week: -6, month: -29 }[range]);
  const to = range === "custom" ? custom.to : day();
  const valid = !!from && !!to && from <= to;
  const q = useQuery(() => (valid ? api.analytics(from, to) : Promise.reject("The start date must come before the end date.")), [from, to]);
  return (
    <Page title="Analytics" aside={
      <div className="flex flex-wrap items-center gap-3">
        <a href="#/recap" className="btn btn-quiet no-underline">Weekly recap</a>
        {range === "custom" && (
          <span className="flex items-center gap-2 text-sm text-muted">
            <input type="date" className="field !w-38" aria-label="From" max={custom.to} value={custom.from} onChange={(e) => setCustom({ ...custom, from: e.target.value })} />
            to
            <input type="date" className="field !w-38" aria-label="To" min={custom.from} max={day()} value={custom.to} onChange={(e) => setCustom({ ...custom, to: e.target.value })} />
          </span>
        )}
        <Choice label="Range" value={range} onChange={setRange}
          options={[{ id: "day", name: "Day" }, { id: "week", name: "Week" }, { id: "month", name: "Month" }, { id: "custom", name: "Custom" }]} />
      </div>
    }>
      <Loaded q={q} height={600}>{(d) => <Report d={d} from={from} to={to} />}</Loaded>
    </Page>
  );
}

function Report({ d, from, to }: { d: Data; from: string; to: string }) {
  const facts: [string, React.ReactNode][] = [
    ["Focused", duration(d.secs)],
    ["Sessions finished", d.completed],
    ["Average session", duration(d.average)],
    ["Distractions blocked", d.blocked],
    ["Tasks done", d.tasksDone],
  ];
  const always: [string, React.ReactNode][] = [
    ["Today", duration(d.today)],
    ["This week", duration(d.week)],
    ["This month", duration(d.month)],
    ["Current streak", plural(d.streak, "day")],
    ["Longest streak", plural(d.longest, "day")],
    ["Best day", d.best?.secs ? `${duration(d.best.secs)}, ${show(parse(d.best.day), { day: "numeric", month: "short" })}` : "None yet"],
    ["Tasks to do", d.tasksOpen],
  ];
  return (
    <div className="grid gap-5">
      <Panel>
        <dl className="mb-8 flex flex-wrap gap-x-12 gap-y-4">
          {facts.map(([k, v]) => (
            <div key={k} className="flex flex-col-reverse"><dt className="text-sm text-muted">{k}</dt><dd className="num text-2xl font-medium tracking-tight">{v}</dd></div>
          ))}
        </dl>
        {d.secs ? <Chart days={d.days} from={from} to={to} /> : <p className="text-muted">No focus time in this range yet.</p>}
      </Panel>

      <div className="grid grid-cols-2 items-start gap-5 max-[56rem]:grid-cols-1">
        <Panel title="By category">
          {d.categories.length ? (
            <ul className="grid gap-4">
              {d.categories.map((c) => (
                <li key={c.name}>
                  <p className="mb-1.5 flex justify-between gap-3"><span className="truncate">{c.name}</span><span className="num text-muted">{duration(c.secs)}</span></p>
                  <Bar label={c.name} value={c.secs / d.secs} />
                </li>
              ))}
            </ul>
          ) : <p className="text-muted">Pick a category when you start a session.</p>}
        </Panel>
        <Panel title="Most frequent distractions">
          {d.targets.length ? (
            <ol className="divide-y divide-rule">
              {d.targets.map((t) => (
                <li key={t.kind + t.target} className="flex justify-between gap-3 py-2 first:pt-0"><span className="truncate">{t.target}</span><span className="num text-muted">{plural(t.count, "time")}</span></li>
              ))}
            </ol>
          ) : <p className="text-muted">Nothing pulled you away in this range.</p>}
        </Panel>
        <Panel title="All time">
          <dl className="grid gap-2">
            {always.map(([k, v]) => <div key={k} className="flex justify-between gap-3"><dt className="text-muted">{k}</dt><dd className="num font-medium">{v}</dd></div>)}
          </dl>
        </Panel>
        <Panel title="Last 26 weeks"><Heatmap data={d.heatmap} /></Panel>
      </div>

      <Panel title="Session history">
        {d.history.length ? (
          <div className="overflow-x-auto">
            <table className="w-full text-left">
              <thead className="text-sm text-muted">
                <tr>{["When", "Task", "Category", "Type"].map((h) => <th key={h} className="py-2 pr-4 font-medium whitespace-nowrap">{h}</th>)}<th className="py-2 text-right font-medium">Focused</th></tr>
              </thead>
              <tbody>
                {d.history.map((h) => (
                  <tr key={h.id} className="border-t border-rule">
                    <td className="num py-2.5 pr-4 whitespace-nowrap">{show(new Date(h.started_at * 1000), { day: "numeric", month: "short" })}, {time(h.started_at)}</td>
                    <td className="max-w-60 truncate pr-4">{h.task ?? <span className="text-muted">No task</span>}</td>
                    <td className="pr-4">{h.category}</td>
                    <td className="pr-4 whitespace-nowrap text-muted">{KINDS[h.kind]}{h.completed ? "" : ", ended early"}</td>
                    <td className="num text-right">{duration(h.focus_secs)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : <p className="text-muted">No sessions in this range.</p>}
      </Panel>
    </div>
  );
}

/** Every day in the range, with zeros where nothing was recorded. */
function fill(days: DaySecs[], from: string, to: string) {
  const known = new Map(days.map((d) => [d.day, d.secs]));
  const out: { day: string; minutes: number }[] = [];
  // ponytail: a bar per day, so cap at a year; group by month if longer ranges matter.
  for (let d = parse(from); iso(d) <= to && out.length < 366; d.setDate(d.getDate() + 1)) {
    out.push({ day: iso(d), minutes: Math.round((known.get(iso(d)) ?? 0) / 60) });
  }
  return out;
}

function Chart({ days, from, to }: { days: DaySecs[]; from: string; to: string }) {
  const data = useMemo(() => fill(days, from, to), [days, from, to]);
  const label = (d: string) => show(parse(d), data.length > 7 ? { day: "numeric", month: "short" } : { weekday: "short" });
  const tick = { fill: "var(--color-muted)", fontSize: 13 };
  return (
    <div role="img" aria-label={`Focus time per day, ${data.length} days`}>
      <ResponsiveContainer width="100%" height={240}>
        <BarChart data={data} margin={{ left: 0, right: 0, top: 4, bottom: 0 }}>
          <CartesianGrid vertical={false} stroke="var(--color-rule)" />
          <XAxis dataKey="day" tickFormatter={label} tick={tick} tickLine={false} axisLine={false} minTickGap={24} />
          <YAxis tickFormatter={(m) => duration(m * 60)} tick={tick} tickLine={false} axisLine={false} width={56} allowDecimals={false} />
          <Tooltip cursor={{ fill: "var(--color-sunken)" }} isAnimationActive={false}
            content={({ active, payload }) => {
              const p = payload?.[0]?.payload as { day: string; minutes: number } | undefined;
              return active && p ? (
                <p className="rounded-lg bg-board px-3 py-2 text-sm text-board-type">{show(parse(p.day), { weekday: "short", day: "numeric", month: "short" })}: {duration(p.minutes * 60)}</p>
              ) : null;
            }} />
          <Column dataKey="minutes" fill="var(--color-accent)" radius={[4, 4, 0, 0]} maxBarSize={40} isAnimationActive={false} />
        </BarChart>
      </ResponsiveContainer>
    </div>
  );
}

function Heatmap({ data }: { data: DaySecs[] }) {
  const known = new Map(data.map((d) => [d.day, d.secs]));
  const weekday = (new Date().getDay() + 6) % 7; // Monday first
  const days = Array.from({ length: 25 * 7 + weekday + 1 }, (_, i) => day(i - 25 * 7 - weekday));
  const step = (s: number) => (s === 0 ? 0 : s < 1800 ? 30 : s < 3600 ? 50 : s < 7200 ? 75 : 100);
  return (
    <>
      <div className="grid grid-flow-col grid-cols-[repeat(26,minmax(0,1fr))] grid-rows-7 gap-[3px]" role="img" aria-label={`Focus on ${plural(data.length, "day")} in the last 26 weeks`}>
        {days.map((d) => {
          const secs = known.get(d) ?? 0;
          return (
            <span key={d} title={`${show(parse(d), { day: "numeric", month: "short" })}: ${duration(secs)}`} className="aspect-square rounded-[3px]"
              style={{ background: `color-mix(in oklab, var(--color-accent) ${step(secs)}%, var(--color-sunken))` }} />
          );
        })}
      </div>
      <p className="mt-3 flex items-center gap-1.5 text-sm text-muted">
        None {[0, 30, 50, 75, 100].map((n) => <span key={n} className="size-3 rounded-[3px]" style={{ background: `color-mix(in oklab, var(--color-accent) ${n}%, var(--color-sunken))` }} />)} 2h or more
      </p>
    </>
  );
}
