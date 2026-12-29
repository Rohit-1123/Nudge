import { TimerPanel } from "../components/TimerPanel";
import { Bar, Loaded, Page, Panel } from "../components/ui";
import { Week } from "../components/Week";
import { api, type Dashboard as Data } from "../lib/api";
import { day, duration, isBreak, iso, plural, show, time } from "../lib/format";
import { useNudge, useQuery, useSettings } from "../lib/store";

function greeting(name: string) {
  const h = new Date().getHours();
  const part = h < 5 ? "Still up" : h < 12 ? "Good morning" : h < 18 ? "Good afternoon" : "Good evening";
  return name ? `${part}, ${name}` : part;
}

export default function Dashboard() {
  const s = useSettings();
  const q = useQuery(api.dashboard);
  return (
    <Page title={greeting(s.name)}>
      <div className="grid grid-cols-[minmax(0,1fr)_18rem] items-start gap-5 max-[70rem]:grid-cols-1">
        <TimerPanel simple />
        <Loaded q={q} height={300}>{(d) => <Today d={d} />}</Loaded>
      </div>
      <div className="mt-5 grid grid-cols-2 gap-5 max-[56rem]:grid-cols-1">
        <Panel title="Last seven days">
          <Loaded q={q} height={176}>{(d) => <Week data={d.week} />}</Loaded>
        </Panel>
        <Panel title="Recent activity">
          <Loaded q={q} height={176}>{(d) => <Recent d={d} />}</Loaded>
        </Panel>
      </div>
    </Page>
  );
}

function Today({ d }: { d: Data }) {
  const s = useSettings();
  const session = useNudge((n) => n.timer?.session);
  const live = session && !isBreak(session.kind) ? session.elapsedMs / 1000 : 0;
  const secs = d.todaySecs + live;
  const goal = s.dailyGoalMin * 60;
  const rows: [string, string, string][] = [
    ["Streak", plural(d.streak, "day"), "rewards"],
    ["Level", String(d.reward.level), "rewards"],
    ["Distractions blocked", String(d.todayBlocked), "analytics"],
  ];
  return (
    <Panel title="Today">
      <p className="num text-3xl font-medium tracking-tight">{duration(secs)}</p>
      <p className="mt-1 mb-3 text-sm text-muted">
        {secs >= goal ? `Past your ${duration(goal)} goal` : `of a ${duration(goal)} goal`}{d.todaySessions > 0 && `, in ${plural(d.todaySessions, "session")}`}
      </p>
      <Bar label="Daily goal" value={secs / goal} />
      <ul className="-mx-2 mt-4">
        {rows.map(([name, value, page]) => (
          <li key={name}>
            <a href={`#/${page}`} className="flex min-h-10 items-center justify-between gap-3 rounded-lg px-2 no-underline transition-colors duration-150 hover:bg-sunken active:bg-rule">
              <span className="text-muted">{name}</span><span className="num font-medium">{value}</span>
            </a>
          </li>
        ))}
      </ul>
    </Panel>
  );
}

function Recent({ d }: { d: Data }) {
  if (!d.recent.length) return <p className="text-muted">What you focus on, finish and get pulled away by will show up here.</p>;
  const what = (r: Data["recent"][number]) => {
    if (r.type === "session") return `${duration(r.secs)}${r.flag ? "" : ", ended early"}`;
    if (r.type === "task") return "Done";
    return `${r.flag ? "Blocked" : "Warned"}${r.count > 1 ? ` ${r.count} times` : ""}`;
  };
  return (
    <ul className="divide-y divide-rule">
      {d.recent.map((r) => (
        <li key={`${r.type} ${r.label} ${r.at} ${r.flag}`} className="flex items-baseline gap-3 py-2 first:pt-0 last:pb-0">
          <span className="min-w-0 flex-1 truncate">{r.label}</span>
          <span className="text-sm text-muted">{what(r)}</span>
          <span className="num w-18 text-right text-sm text-muted">{iso(new Date(r.at * 1000)) === day() ? time(r.at) : show(new Date(r.at * 1000), { weekday: "short" })}</span>
        </li>
      ))}
    </ul>
  );
}
