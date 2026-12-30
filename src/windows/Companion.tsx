import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useRef, useState } from "react";
import { characterOf, type Mood } from "../characters";
import { Pet } from "../characters/Pet";
import { speak } from "../characters/voice";
import { api } from "../lib/api";
import { clock, isBreak } from "../lib/format";
import { useNudge, useSettings } from "../lib/store";

interface Action { label: string; run: string }
const NAP_AFTER = 120_000;
const win = getCurrentWindow();

export default function Companion() {
  const s = useSettings();
  const session = useNudge((n) => n.timer?.session ?? null);
  const [reaction, setReaction] = useState<{ mood: Mood; text: string; action?: Action | null } | null>(null);
  const [fidget, setFidget] = useState<Mood>("idle");
  const [napping, setNapping] = useState(false);
  const [touched, touch] = useState(0);
  const press = useRef<{ x: number; y: number } | null>(null);
  const clear = useRef(0);

  // Reads settings when it plays, so listeners set up once still use the current companion.
  function voice(mood: Mood) {
    const now = useNudge.getState().settings;
    if (now?.voice && now.showCompanion) speak(characterOf(now.character).voice, mood, now.volume);
  }

  function react(mood: Mood, text: string, ms: number, action?: Action | null) {
    voice(mood);
    setReaction({ mood, text, action });
    clearTimeout(clear.current);
    clear.current = window.setTimeout(() => setReaction(null), ms);
  }

  function act({ run }: Action) {
    setReaction(null);
    if (run === "snooze") api.snooze().catch((e) => react("tilt", String(e), 4000));
    else if (run === "resume") api.setRunning(true).catch((e) => react("tilt", String(e), 4000));
    else if (run === "stay") void api.stay();
    else if (run !== "here") void api.openMain(run); // "here" only needed the click
  }

  useEffect(() => {
    const off = listen<{ mood: Mood; text: string; ms: number; action: Action | null }>("react", ({ payload: p }) => react(p.mood, p.text, p.ms, p.action));
    // Settle back onto the screen once a drag ends; Rust says no while the button is still down.
    let settle = 0;
    const later = () => {
      clearTimeout(settle);
      settle = window.setTimeout(async () => { if (!(await api.companionMoved())) later(); }, 350);
    };
    const moved = win.onMoved(later);
    return () => {
      clearTimeout(settle);
      void off.then((f) => f());
      void moved.then((f) => f());
    };
  }, []);

  // Glance around now and then.
  useEffect(() => {
    if (!s.animations || napping) return;
    let t = 0;
    const queue = () => {
      t = window.setTimeout(() => {
        setFidget(Math.random() < 0.5 ? "look" : "tilt");
        t = window.setTimeout(() => { setFidget("idle"); queue(); }, 1600);
      }, 7000 + Math.random() * 9000);
    };
    queue();
    return () => { clearTimeout(t); setFidget("idle"); };
  }, [s.animations, napping]);

  const awake = !!session?.running && !isBreak(session.kind);
  useEffect(() => {
    setNapping(false);
    if (awake) return;
    const t = setTimeout(() => { setNapping(true); voice("sleep"); }, NAP_AFTER);
    return () => clearTimeout(t);
  }, [awake, touched]);

  const mood = reaction?.mood ?? (napping ? "sleep" : fidget);
  return (
    <div style={{ zoom: s.size, opacity: s.opacity }} className="flex h-[278px] w-[200px] flex-col items-center justify-end">
      {reaction?.text && (
        <div role="status" className="mb-1 max-w-[190px] rounded-xl bg-board px-3 py-1.5 text-center text-sm font-medium text-board-type">
          <p className={reaction.action ? "truncate" : ""}>{reaction.text}</p>
          {reaction.action && <button type="button" className="mt-1 mb-0.5 h-8 rounded-lg bg-surface px-3 text-ink hover:bg-sunken active:translate-y-px" onClick={() => act(reaction.action!)}>{reaction.action.label}</button>}
        </div>
      )}
      <button
        type="button"
        aria-label="Companion. Click to pet, double-click for the dashboard, right-click for the menu."
        className="cursor-grab rounded-3xl active:cursor-grabbing"
        onPointerDown={(e) => { if (e.button === 0) press.current = { x: e.screenX, y: e.screenY }; }}
        onPointerMove={(e) => {
          const p = press.current;
          if (p && Math.hypot(e.screenX - p.x, e.screenY - p.y) > 4) {
            press.current = null;
            void win.startDragging();
          }
        }}
        onPointerUp={() => { press.current = null; }}
        onClick={() => { touch((n) => n + 1); react("happy", "", 2100); }}
        onDoubleClick={() => void api.openMain()}
        onContextMenu={(e) => { e.preventDefault(); void api.companionMenu(); }}
      >
        <Pet {...s} mood={mood} animated={s.animations} className="size-[160px]" />
      </button>
      <p className={`num mt-0.5 mb-1 h-7 rounded-full bg-board px-3 text-sm leading-7 font-medium text-board-type ${session && s.showTimer ? "" : "invisible"}`}>
        {session ? `${clock(session.plannedMs - session.elapsedMs)}${session.running ? "" : " paused"}` : "00:00"}
      </p>
    </div>
  );
}
