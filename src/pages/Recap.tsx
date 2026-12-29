import { Pet } from "../characters/Pet";
import { Loaded, Page, Panel } from "../components/ui";
import { Week } from "../components/Week";
import { api, type Recap as Data } from "../lib/api";
import { duration, parse, plural, show } from "../lib/format";
import { useQuery, useSettings } from "../lib/store";
import { useRoute } from "../windows/Main";

export default function Recap() {
  const s = useSettings();
  const [, arg] = useRoute();
  const back = Math.min(520, Math.max(0, Math.trunc(Number(arg)) || 0));
  const q = useQuery(() => api.recap(back), [back]);
  return (
    <Page title={back === 0 ? "This week" : back === 1 ? "Last week" : `${back} weeks ago`} aside={
      <div className="flex gap-2">
        <a className="btn btn-plain no-underline" href={`#/recap/${back + 1}`}>Week before</a>
        {back > 0 && <a className="btn btn-plain no-underline" href={`#/recap/${back - 1}`}>Week after</a>}
      </div>
    }>
      <Loaded q={q} height={480}>
        {(d) => (
          <div className="grid gap-5">
            <Panel className="flex flex-wrap items-center gap-8">
              <Pet {...s} mood={d.secs ? "happy" : "idle"} animated={s.animations} className="size-36 shrink-0" />
              <div className="min-w-60 flex-1">
                <h2 className="!text-2xl">{d.secs ? `You focused for ${duration(d.secs)}.` : "A quiet week. That’s allowed."}</h2>
                <p className="mt-2 text-muted">{compare(d)}</p>
              </div>
            </Panel>
            {d.secs > 0 && (
              <div className="grid grid-cols-2 items-start gap-5 max-[56rem]:grid-cols-1">
                <Panel title="Day by day"><Week data={d.days} from={d.from} /></Panel>
                <Panel title="Worth knowing">
                  <dl className="grid gap-3">
                    {facts(d).map(([k, v]) => <div key={k} className="flex justify-between gap-3"><dt className="text-muted">{k}</dt><dd className="num text-right font-medium">{v}</dd></div>)}
                  </dl>
                </Panel>
              </div>
            )}
          </div>
        )}
      </Loaded>
    </Page>
  );
}

function compare(d: Data) {
  const dates = `${show(parse(d.from), { day: "numeric", month: "short" })} to ${show(parse(d.to), { day: "numeric", month: "short" })}.`;
  const change = Math.round((d.secs - d.previous) / 60) * 60;
  if (!d.secs || !d.previous) return dates;
  if (!change) return `${dates} The same as the week before.`;
  return `${dates} That’s ${duration(Math.abs(change))} ${change > 0 ? "more" : "less"} than the week before.`;
}

function facts(d: Data): [string, string][] {
  const out: [string, string][] = [["Sessions finished", String(d.sessions)]];
  if (d.best) out.push(["Best day", `${show(parse(d.best.day), { weekday: "long" })}, ${duration(d.best.secs)}`]);
  if (d.category) out.push(["Most time on", `${d.category.name}, ${duration(d.category.secs)}`]);
  if (d.tasksDone) out.push(["Tasks done", String(d.tasksDone)]);
  out.push(["Top distraction", d.target ? `${d.target.target}, ${plural(d.target.count, "time")}` : "None"]);
  return out;
}
