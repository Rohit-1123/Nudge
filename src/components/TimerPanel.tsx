import { Minus, Pause, Play, Plus, Square } from "lucide-react";
import { useEffect, useState } from "react";
import { Pet } from "../characters/Pet";
import { api, type Kind, type Settings } from "../lib/api";
import { clock, isBreak, KINDS } from "../lib/format";
import { attempt, saveSettings, useNudge, useQuery, useSettings } from "../lib/store";
import { Choice, NumberField } from "./ui";

const minutesOf = (k: Kind, s: Settings) =>
  ({ pomodoro: s.pomodoroMin, deep: s.deepMin, custom: s.customMin, short_break: s.shortBreakMin, long_break: s.longBreakMin })[k];

/** `simple` offers one break, the one that is due. */
export function TimerPanel({ simple = false }: { simple?: boolean }) {
  const timer = useNudge((s) => s.timer)!;
  const s = useSettings();
  const { session, next, lastFocus } = timer;
  const [kind, setKind] = useState<Kind>(next ?? lastFocus?.kind ?? "pomodoro");
  const [category, setCategory] = useState(lastFocus?.category ?? s.defaultCategory);
  const [task, setTask] = useState("");
  const [busy, setBusy] = useState(false);
  const categories = useQuery(api.categories).data ?? [];
  const tasks = useQuery(api.tasks).data ?? [];
  const blind = useQuery(api.bridge).data?.blind;
  const open = tasks.filter((t) => !t.done_at);

  useEffect(() => { if (next) setKind(next); }, [next]);

  const total = session?.plannedMs ?? minutesOf(kind, s) * 60_000;
  const elapsed = session?.elapsedMs ?? 0;
  const progress = elapsed / total;
  const shown = session?.kind ?? kind;
  const working = tasks.find((t) => t.id === session?.taskId);
  const mood = session?.running ? (isBreak(session.kind) ? "happy" : "idle") : "sleep";

  async function begin() {
    setBusy(true);
    await attempt((async () => {
      const title = task.trim();
      let id: number | null = null;
      if (title && !isBreak(kind)) {
        const known = open.find((t) => t.title.toLowerCase() === title.toLowerCase());
        id = known?.id ?? await api.saveTask({ id: null, title, description: "", category, priority: 1, estimate_min: null });
      }
      await api.start(kind, category, id, minutesOf(kind, s));
    })());
    setBusy(false);
  }

  const due: Kind = next === "long_break" ? "long_break" : "short_break";
  const kinds = (Object.keys(KINDS) as Kind[]).filter((k) => !simple || !isBreak(k) || k === due);
  const setCustom = (n: number) => saveSettings({ customMin: Math.min(480, Math.max(1, n)) });

  const status = !session
    ? next && !isBreak(next) ? "Break’s over" : next ? "Session done. Take a break?" : "Ready when you are"
    : timer.recovered ? "Picked up where you left off" : session.running ? KINDS[shown] : "Paused";

  return (
    <section className="panel flex flex-col items-center gap-6 !p-8" aria-label="Focus timer">
      {session ? (
        <p className="flex h-10 max-w-full items-center gap-2 text-muted">
          <span className="truncate">{isBreak(session.kind) ? "Rest your eyes" : working?.title ?? session.category}</span>
        </p>
      ) : (
        <Choice label="Session type" value={kind} onChange={setKind}
          options={kinds.map((id) => ({ id, name: simple && isBreak(id) ? "Break" : KINDS[id] }))} />
      )}

      <div className="text-center">
        <p className="num text-[clamp(4rem,11vw,7rem)] leading-none font-medium tracking-[-0.03em]" role="timer">{clock(total - elapsed)}</p>
        {!session && kind === "custom" ? (
          <div className="mt-4 flex items-center justify-center gap-2">
            <button type="button" className="btn btn-plain !px-3" aria-label="5 minutes less" disabled={s.customMin <= 1} onClick={() => setCustom(s.customMin - 5)}><Minus size={16} /></button>
            <NumberField aria-label="Custom length in minutes" min={1} max={480} value={s.customMin} onChange={setCustom} />
            <span className="text-muted">min</span>
            <button type="button" className="btn btn-plain !px-3" aria-label="5 minutes more" disabled={s.customMin >= 480} onClick={() => setCustom(s.customMin + 5)}><Plus size={16} /></button>
          </div>
        ) : <p className="mt-3 text-muted" aria-live="polite">{status}</p>}
      </div>

      {/* The companion walks the session’s progress line. */}
      <div className="w-full max-w-lg pr-20">
        <div className="transition-transform duration-1000 ease-linear" style={{ transform: `translateX(${progress * 100}%)` }}>
          <a href="#/companion" title="Your companion" aria-label="Your companion" className="block w-20 rounded-xl">
            <Pet {...s} mood={mood} animated={s.animations} className="size-20" />
          </a>
        </div>
        <div className="-mt-1 -mr-20 h-1.5 overflow-hidden rounded-full bg-sunken">
          <div className="h-full origin-left bg-accent transition-transform duration-1000 ease-linear" style={{ transform: `scaleX(${progress})` }} />
        </div>
      </div>

      {!session && !isBreak(kind) && (
        <div className="grid w-full max-w-lg grid-cols-[minmax(0,1fr)_10rem] gap-3 max-sm:grid-cols-1">
          <input className="field" name="task" aria-label="Current task" placeholder="What are you working on?" list="open-tasks" autoComplete="off" maxLength={200}
            value={task} onKeyDown={(e) => e.key === "Enter" && !busy && begin()}
            onChange={(e) => {
              setTask(e.target.value);
              const known = open.find((t) => t.title === e.target.value);
              if (known) setCategory(known.category);
            }} />
          <datalist id="open-tasks">{open.map((t) => <option key={t.id} value={t.title} />)}</datalist>
          <select className="field" name="category" aria-label="Category" value={category} onChange={(e) => setCategory(e.target.value)}>
            {!categories.some((c) => c.name === category) && <option>{category}</option>}
            {categories.map((c) => <option key={c.id}>{c.name}</option>)}
          </select>
        </div>
      )}

      <div className="flex gap-3">
        {!session && (
          <button type="button" className="btn btn-primary min-w-40" disabled={busy} onClick={begin}>
            <Play size={16} /> {isBreak(kind) ? "Start break" : "Start focusing"}
          </button>
        )}
        {session && (
          <>
            <button type="button" className="btn btn-primary min-w-32" onClick={() => attempt(api.setRunning(!session.running))}>
              {session.running ? <><Pause size={16} /> Pause</> : <><Play size={16} /> Resume</>}
            </button>
            <button type="button" className="btn btn-plain" onClick={() => attempt(api.stop())}><Square size={14} /> Stop</button>
            <button type="button" className="btn btn-plain" disabled={session.plannedMs >= 480 * 60_000} onClick={() => attempt(api.extend())}><Plus size={16} /> 5 min</button>
          </>
        )}
      </div>

      {blind && !isBreak(shown) && (
        <p className="text-center text-sm">Websites aren’t blocked yet. <a href="#/settings/blocking" className="font-medium">Connect your browser</a></p>
      )}
    </section>
  );
}
