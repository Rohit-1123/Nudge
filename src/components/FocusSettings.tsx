import { api } from "../lib/api";
import { saveSettings, useQuery, useSettings } from "../lib/store";
import { Minutes, Switch } from "./ui";

export function FocusSettings() {
  const s = useSettings();
  const categories = useQuery(api.categories).data ?? [];
  return (
    <div className="divide-y divide-rule">
      <Minutes label="Pomodoro" value={s.pomodoroMin} onChange={(pomodoroMin) => saveSettings({ pomodoroMin })} />
      <Minutes label="Deep work" value={s.deepMin} onChange={(deepMin) => saveSettings({ deepMin })} />
      <Minutes label="Custom" value={s.customMin} onChange={(customMin) => saveSettings({ customMin })} />
      <Minutes label="Short break" value={s.shortBreakMin} onChange={(shortBreakMin) => saveSettings({ shortBreakMin })} />
      <Minutes label="Long break" value={s.longBreakMin} onChange={(longBreakMin) => saveSettings({ longBreakMin })} />
      <Minutes label="Long break after" unit="sessions" max={12} value={s.sessionsBeforeLong} onChange={(sessionsBeforeLong) => saveSettings({ sessionsBeforeLong })} />
      <Minutes label="Daily goal" min={5} max={1440} value={s.dailyGoalMin} onChange={(dailyGoalMin) => saveSettings({ dailyGoalMin })} />
      <Switch label="Start breaks automatically" checked={s.autoBreak} onChange={(autoBreak) => saveSettings({ autoBreak })} />
      <Switch label="Start the next session automatically" checked={s.autoNext} onChange={(autoNext) => saveSettings({ autoNext })} />
      <Switch label="Ask if I’m still there" hint="After 10 minutes without mouse or keyboard. No answer for a minute pauses the timer and takes the quiet time off." checked={s.awayCheck} onChange={(awayCheck) => saveSettings({ awayCheck })} />
      <Switch label="Strict mode" hint="Closes distractions at once, and makes you wait 10 seconds to pause or stop" checked={s.blockMode === "strict"}
        onChange={(on) => saveSettings({ blockMode: on ? "strict" : "normal" })} />
      <div className="flex min-h-11 items-center justify-between gap-6 py-1">
        <label htmlFor="default-category">Default category</label>
        <select id="default-category" className="field !w-44" value={s.defaultCategory} onChange={(e) => saveSettings({ defaultCategory: e.target.value })}>
          {categories.map((c) => <option key={c.id}>{c.name}</option>)}
        </select>
      </div>
    </div>
  );
}
