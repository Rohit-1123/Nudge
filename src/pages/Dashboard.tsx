import { Pet } from "../characters/Pet";
import { TimerPanel } from "../components/TimerPanel";
import { Bar, Loaded, Page, Panel } from "../components/ui";
import { Week } from "../components/Week";
import { characterOf } from "../characters";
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
        <TimerPanel />
        <Loaded q={q} height={420}>{(d) => <Today d={d} />}</Loaded>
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
  return (
    <div className="grid gap-5 max-[70rem]:grid-cols-2 max-sm:grid-cols-1">
      <Panel title="Today">
        <p className="num text-3xl font-medium tracking-tight">{duration(secs)}</p>
        <p className="mt-1 mb-3 text-sm text-muted">{secs >= goal ? `Past your ${duration(goal)} goal` : `of a ${duration(goal)} goal`}</p>
        <Bar label="Daily goal" value={secs / goal} />
        <dl className="mt-5 grid gap-2">
          {[["Streak", plural(d.streak, "day")], ["Sessions finished", d.todaySessions], ["Distractions blocked", d.todayBlocked]].map(([k, v]) => (
            <div key={k} className="flex justify-between gap-3"><dt className="text-muted">{k}</dt><dd className="num font-medium">{v}</dd></div>
          ))}
        </dl>
      </Panel>
      <a href="#/companion" className="panel flex items-center gap-4 !p-4 no-underline transition-transform duration-150 hover:-translate-y-0.5 active:translate-y-0">
        <Pet {...s} animated={false} className="size-16 shrink-0" />
        <span className="min-w-0 flex-1">
          <span className="block font-medium">{characterOf(s.character).name}</span>
          <span className="mb-2 block text-sm text-muted">Level {d.reward.level}</span>
          <Bar label="Progress to the next level" value={(d.reward.xp - d.reward.from) / (d.reward.to - d.reward.from)} />
        </span>
      </a>
    </div>
  );
}

function Recent({ d }: { d: Data }) {
  if (!d.recent.length) return <p className="text-muted">Finished sessions, closed distractions and completed tasks will show up here.</p>;
  const what = (r: Data["recent"][number]) =>
    r.type === "session" ? `${duration(r.secs)}${r.flag ? "" : ", ended early"}` : r.type === "task" ? "Task done" : r.flag ? "Blocked" : "Warned";
  return (
    <ul className="divide-y divide-rule">
      {d.recent.map((r) => (
        <li key={`${r.type}${r.id}`} className="flex items-baseline gap-3 py-2 first:pt-0 last:pb-0">
          <span className="min-w-0 flex-1 truncate">{r.label}</span>
          <span className="text-sm text-muted">{what(r)}</span>
          <span className="num w-18 text-right text-sm text-muted">{iso(new Date(r.at * 1000)) === day() ? time(r.at) : show(new Date(r.at * 1000), { weekday: "short" })}</span>
        </li>
      ))}
    </ul>
  );
}
