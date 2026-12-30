import { listen } from "@tauri-apps/api/event";
import { Award, ChartNoAxesColumn, House, ListTodo, RefreshCw, PawPrint, Settings as Gear, Timer } from "lucide-react";
import { lazy, Suspense, useEffect, useState } from "react";
import logo from "../../src-tauri/icon.svg";
import { setAmbience } from "../lib/ambience";
import { api } from "../lib/api";
import { isBreak } from "../lib/format";
import { attempt, useNudge, useSettings } from "../lib/store";
import Dashboard from "../pages/Dashboard";
import { Setup } from "./Setup";

const PAGES = [
  { id: "dashboard", name: "Dashboard", icon: House, View: Dashboard },
  { id: "tasks", name: "Tasks", icon: ListTodo, View: lazy(() => import("../pages/Tasks")) },
  { id: "focus", name: "Focus", icon: Timer, View: lazy(() => import("../pages/Focus")) },
  { id: "analytics", name: "Analytics", icon: ChartNoAxesColumn, View: lazy(() => import("../pages/Analytics")) },
  { id: "companion", name: "Companion", icon: PawPrint, View: lazy(() => import("../pages/Companion")) },
  { id: "rewards", name: "Rewards", icon: Award, View: lazy(() => import("../pages/Rewards")) },
  { id: "settings", name: "Settings", icon: Gear, View: lazy(() => import("../pages/Settings")) },
];

const RECAP = { id: "recap", View: lazy(() => import("../pages/Recap")) };

export function useRoute() {
  const read = () => location.hash.replace(/^#\/?/, "").split("/");
  const [route, set] = useState(read);
  useEffect(() => {
    const on = () => set(read());
    addEventListener("hashchange", on);
    return () => removeEventListener("hashchange", on);
  }, []);
  return route;
}

function useTheme(theme: string) {
  useEffect(() => {
    const dark = matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      document.documentElement.dataset.theme = theme === "system" ? (dark.matches ? "dark" : "light") : theme;
    };
    apply();
    dark.addEventListener("change", apply);
    return () => dark.removeEventListener("change", apply);
  }, [theme]);
}

/** Strict mode's pause for thought, with a way back. */
function Wait() {
  const wait = useNudge((n) => n.wait);
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    if (!wait) return;
    setNow(Date.now());
    const t = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(t);
  }, [wait]);
  if (!wait) return null;
  return (
    <div role="alert" className="fixed top-6 left-1/2 z-50 flex -translate-x-1/2 items-center gap-4 rounded-xl bg-board py-2 pr-2 pl-4 text-sm text-board-type shadow-panel">
      <p>{wait.what} in <span className="num" aria-hidden="true">{Math.min(10, Math.max(1, Math.ceil((wait.until - now) / 1000)))}</span><span className="sr-only">10</span> s</p>
      <button type="button" className="btn btn-plain" onClick={() => void api.stay()}>Keep going</button>
    </div>
  );
}

export default function Main() {
  const s = useSettings();
  const message = useNudge((n) => n.message);
  const update = useNudge((n) => n.update);
  const [id] = useRoute();
  const page = [...PAGES, RECAP].find((p) => p.id === id) ?? PAGES[0]!;
  const session = useNudge((n) => n.timer?.session);
  const focusing = !!session?.running && !isBreak(session.kind);
  // This window lives on when closed to the tray, so the sound does too.
  useEffect(() => setAmbience(focusing ? s.ambience : "none", s.ambienceVolume), [focusing, s.ambience, s.ambienceVolume]);
  useTheme(s.theme);
  useEffect(() => {
    const off = listen<string>("open", (e) => { location.hash = `/${e.payload}`; });
    return () => void off.then((f) => f());
  }, []);
  useEffect(() => { scrollTo(0, 0); }, [page.id]);

  const toast = message && (
    <p role="alert" className="fixed right-6 bottom-6 z-50 max-w-sm rounded-xl bg-board px-4 py-3 text-sm text-board-type shadow-panel">{message}</p>
  );
  if (!s.onboarded) return <><Setup />{toast}</>;

  return (
    <div className="grid min-h-screen grid-cols-[13rem_minmax(0,1fr)] max-[56rem]:grid-cols-[4rem_minmax(0,1fr)]">
      <nav aria-label="Main" className="sticky top-0 flex h-screen flex-col gap-1 bg-side p-3">
        <a href="#/dashboard" aria-label="Nudge, dashboard" className="mb-4 flex h-12 items-center gap-2 px-1 text-lg font-semibold tracking-tight no-underline">
          <img src={logo} width="32" height="32" alt="" className="shrink-0" />
          <span className="max-[56rem]:hidden">Nudge</span>
        </a>
        {PAGES.map((p) => (
          <a key={p.id} href={`#/${p.id}`} aria-current={p === page ? "page" : undefined} title={p.name}
            className={`flex h-10 items-center gap-3 rounded-lg px-3 font-medium no-underline transition-colors duration-150 max-[56rem]:justify-center max-[56rem]:px-0 ${
              p === page ? "bg-surface text-ink shadow-knob" : "text-muted hover:bg-sunken hover:text-ink"}`}>
            <p.icon size={18} strokeWidth={1.75} aria-hidden="true" />
            <span className="max-[56rem]:sr-only">{p.name}</span>
          </a>
        ))}
        {update && (
          <button type="button" className="btn btn-plain mt-auto !px-3" title={`Restart to get version ${update}`} onClick={() => attempt(api.installUpdate())}>
            <RefreshCw size={16} aria-hidden="true" /><span className="max-[56rem]:sr-only">Restart to update</span>
          </button>
        )}
      </nav>
      <main className="mx-auto w-full max-w-6xl p-8 max-[56rem]:p-5">
        <Suspense fallback={<div className="skeleton h-96" aria-busy="true" />}>
          <page.View />
        </Suspense>
      </main>
      <Wait />
      {toast}
    </div>
  );
}
