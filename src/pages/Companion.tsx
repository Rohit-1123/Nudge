import { useState } from "react";
import { characterOf, type Mood } from "../characters";
import { Pet } from "../characters/Pet";
import { speak } from "../characters/voice";
import { Behaviour, Looks } from "../components/CompanionSettings";
import { Page, Panel } from "../components/ui";
import { api } from "../lib/api";
import { attempt, useSettings } from "../lib/store";

const MOODS: { id: Mood; name: string }[] = [
  { id: "idle", name: "Watching" }, { id: "look", name: "Looking" }, { id: "tilt", name: "Curious" }, { id: "happy", name: "Happy" },
  { id: "annoyed", name: "Annoyed" }, { id: "celebrate", name: "Celebrating" }, { id: "sleep", name: "Asleep" },
];

export default function Companion() {
  const s = useSettings();
  const [mood, setMood] = useState<Mood>("idle");
  return (
    <Page title="Companion">
      <div className="grid grid-cols-2 items-start gap-5 max-[64rem]:grid-cols-1">
        <div className="grid gap-5">
          <Panel>
            <Pet {...s} mood={mood} animated={s.animations} className="mx-auto mt-4 size-56" />
            <p className="mt-4 text-center text-muted">{characterOf(s.character).nature}</p>
            <div className="mt-4 flex flex-wrap justify-center gap-1" role="group" aria-label="Preview a mood">
              {MOODS.map((m) => (
                <button key={m.id} type="button" aria-pressed={mood === m.id} onClick={() => { setMood(m.id); if (s.voice) speak(characterOf(s.character).voice, m.id, s.volume); }}
                  className={`btn btn-quiet ${mood === m.id ? "bg-sunken !text-ink" : ""}`}>{m.name}</button>
              ))}
            </div>
            <div className="mt-5 flex justify-center">
              <button type="button" className="btn btn-primary" disabled={!s.animations || !s.showCompanion} onClick={() => attempt(api.pawPreview())}>Show me the paw</button>
            </div>
          </Panel>
          <Panel title="On your desktop"><Behaviour /></Panel>
        </div>
        <Panel title="Looks"><Looks /></Panel>
      </div>
    </Page>
  );
}
