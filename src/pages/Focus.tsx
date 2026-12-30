import { FocusSettings } from "../components/FocusSettings";
import { TimerPanel } from "../components/TimerPanel";
import { Choice, Page, Panel, Slider } from "../components/ui";
import { api } from "../lib/api";
import { day, plural } from "../lib/format";
import { AMBIENCES, setAmbience, type Ambience } from "../lib/ambience";
import { saveSettings, useNudge, useQuery, useSettings } from "../lib/store";

export default function Focus() {
  const s = useSettings();
  const cycle = useNudge((n) => n.timer?.cycleDay === day() ? n.timer.cycle : 0);
  const on = (useQuery(api.rules).data ?? []).filter((r) => r.enabled && !r.allow).length;
  const left = Math.max(1, s.sessionsBeforeLong - cycle);
  return (
    <Page title="Focus">
      <div className="grid gap-5">
        <TimerPanel />
        <Background />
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

let previewEnds = 0;

function Background() {
  const s = useSettings();
  const running = useNudge((n) => !!n.timer?.session?.running);
  function choose(ambience: Ambience) {
    saveSettings({ ambience });
    clearTimeout(previewEnds);
    if (running) return; // Main is already playing it
    setAmbience(ambience, s.ambienceVolume);
    previewEnds = window.setTimeout(() => {
      if (!useNudge.getState().timer?.session?.running) setAmbience("none", 0);
    }, 5000);
  }
  return (
    <Panel title="Background sound">
      <Choice label="Background sound" value={s.ambience} options={AMBIENCES} onChange={choose} />
      <p className="mt-3 text-muted">{s.ambience === "none" ? "Pick one to hear it. It plays while you focus and stops for breaks." : "Plays while you focus and stops for breaks."}</p>
      {s.ambience !== "none" && <div className="max-w-md"><Slider label="Volume" min={0.05} max={1} value={s.ambienceVolume} onChange={(ambienceVolume) => saveSettings({ ambienceVolume })} /></div>}
    </Panel>
  );
}
