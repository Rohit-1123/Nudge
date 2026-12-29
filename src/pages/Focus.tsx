import { FocusSettings } from "../components/FocusSettings";
import { TimerPanel } from "../components/TimerPanel";
import { Page, Panel } from "../components/ui";
import { api } from "../lib/api";
import { plural } from "../lib/format";
import { useNudge, useQuery, useSettings } from "../lib/store";

export default function Focus() {
  const s = useSettings();
  const cycle = useNudge((n) => n.timer?.cycle ?? 0);
  const on = (useQuery(api.rules).data ?? []).filter((r) => r.enabled && !r.allow).length;
  const left = Math.max(1, s.sessionsBeforeLong - cycle);
  return (
    <Page title="Focus">
      <div className="grid gap-5">
        <TimerPanel />
        <div className="grid grid-cols-[minmax(0,1fr)_18rem] items-start gap-5 max-[70rem]:grid-cols-1">
          <Panel title="Lengths and breaks"><FocusSettings /></Panel>
          <Panel title="This round">
            <p>{plural(left, "session")} until a long break.</p>
            <p className="mt-3">{on ? `${plural(on, "blocking rule")} on, in ${s.blockMode} mode.` : "Nothing is blocked yet."}</p>
            <a href="#/settings/blocking" className="btn btn-plain mt-4 no-underline">Edit blocking</a>
          </Panel>
        </div>
      </div>
    </Page>
  );
}
