import { Lock } from "lucide-react";
import { ACCESSORIES, characterOf, CHARACTERS } from "../characters";
import { Pet } from "../characters/Pet";
import { api } from "../lib/api";
import { attempt, saveSettings, useQuery, useSettings } from "../lib/store";
import { Slider, Switch } from "./ui";

const pick = (on: boolean) =>
  `relative flex flex-col items-center gap-1 rounded-xl p-3 text-sm transition-colors duration-150 disabled:opacity-60 ${
    on ? "bg-accent-soft font-medium" : "bg-sunken hover:bg-rule"}`;

export function Looks() {
  const s = useSettings();
  const level = useQuery(api.rewards).data?.reward.level ?? 1;
  const c = characterOf(s.character);
  const variant = c.variants.find((v) => v.id === s.variant) ?? c.variants[0];
  return (
    <div className="grid gap-6">
      <fieldset>
        <legend className="label">Character</legend>
        <div className="grid grid-cols-2 gap-3">
          {CHARACTERS.map((x) => (
            <button key={x.id} type="button" aria-pressed={x.id === c.id} className={pick(x.id === c.id)}
              onClick={() => x.id !== c.id && saveSettings({ character: x.id, variant: "default" })}>
              <Pet character={x.id} variant="default" animated={false} className="size-20" />
              <span className="font-medium">{x.name}</span>
              <span className="text-muted">{x.nature}</span>
            </button>
          ))}
        </div>
      </fieldset>
      <fieldset>
        <legend className="label">Coat</legend>
        <div className="grid grid-cols-3 gap-3">
          {c.variants.map((v) => (
            <button key={v.id} type="button" aria-pressed={v === variant} className={pick(v === variant)} onClick={() => saveSettings({ variant: v.id })}>
              <Pet character={c.id} variant={v.id} animated={false} className="size-14" />
              {v.name}
            </button>
          ))}
        </div>
      </fieldset>
      <fieldset>
        <legend className="label">Accessory</legend>
        <div className="grid grid-cols-3 gap-3">
          {ACCESSORIES.map((a) => {
            const locked = level < a.level;
            return (
              <button key={a.id} type="button" disabled={locked} aria-pressed={s.accessory === a.id} className={pick(s.accessory === a.id)}
                onClick={() => saveSettings({ accessory: a.id })}>
                <Pet character={c.id} variant={s.variant} accessory={a.id} animated={false} className="size-14" />
                <span>{a.name}</span>
                {locked && <span className="flex items-center gap-1 text-muted"><Lock size={12} /> Level {a.level}</span>}
              </button>
            );
          })}
        </div>
      </fieldset>
    </div>
  );
}

export function Behaviour() {
  const s = useSettings();
  return (
    <div className="divide-y divide-rule">
      <Switch label="Show on the desktop" checked={s.showCompanion} onChange={(showCompanion) => saveSettings({ showCompanion })} />
      <Switch label="Only while a timer is on" checked={s.onlyDuringFocus} onChange={(onlyDuringFocus) => saveSettings({ onlyDuringFocus })} />
      <Switch label="Stay above other windows" checked={s.alwaysOnTop} onChange={(alwaysOnTop) => saveSettings({ alwaysOnTop })} />
      <Switch label="Click through" hint="Clicks reach whatever is behind. Turn it off here or from the tray." checked={s.clickThrough} onChange={(clickThrough) => saveSettings({ clickThrough })} />
      <Switch label="Show the timer" checked={s.showTimer} onChange={(showTimer) => saveSettings({ showTimer })} />
      <Switch label="Voice" hint="Purrs, barks and grumbles to match its mood" checked={s.voice} onChange={(voice) => saveSettings({ voice })} />
      <Slider label="Voice volume" min={0} max={1} value={s.volume} onChange={(volume) => saveSettings({ volume })} />
      <Switch label="Animations" hint="Off also skips the paw; distractions still close" checked={s.animations} onChange={(animations) => saveSettings({ animations })} />
      <Slider label="Animation intensity" min={0.3} max={1.5} value={s.intensity} onChange={(intensity) => saveSettings({ intensity })} />
      <Slider label="Size" min={0.6} max={1.8} value={s.size} onChange={(size) => saveSettings({ size })} />
      <Slider label="Opacity" min={0.3} max={1} value={s.opacity} onChange={(opacity) => saveSettings({ opacity })} />
      <div className="flex min-h-14 items-center justify-between gap-6">
        <span>Position</span>
        <button type="button" className="btn btn-plain" onClick={() => attempt(api.companionReset())}>Reset to corner</button>
      </div>
    </div>
  );
}
