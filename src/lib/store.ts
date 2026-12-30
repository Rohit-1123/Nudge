import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { create } from "zustand";
import { api, type Settings, type Timer } from "./api";

interface Store {
  timer: Timer | null;
  settings: Settings | null;
  /** Goes up whenever stored data changes, so open queries refetch. */
  revision: number;
  message: string | null;
  /** Something Strict mode is making them wait for, and when it happens. */
  wait: { what: string; until: number } | null;
  version: string;
  /** A newer version, downloaded and waiting for a restart. */
  update: string | null;
}

export const useNudge = create<Store>(() => ({ timer: null, settings: null, revision: 0, message: null, wait: null, version: "", update: null }));

/** Loads state and follows the Rust core. Every window calls this once. */
export async function connect() {
  await Promise.all([
    listen<Timer>("timer", (e) => useNudge.setState({ timer: e.payload })),
    listen<Settings>("settings", (e) => useNudge.setState({ settings: e.payload })),
    listen<string>("update", (e) => useNudge.setState({ update: e.payload })),
    listen<{ what: string; ms: number } | null>("wait", ({ payload: p }) => useNudge.setState({ wait: p && { what: p.what, until: Date.now() + p.ms } })),
    listen("bridge", () => useNudge.setState((s) => ({ revision: s.revision + 1 }))),
    listen("changed", () => useNudge.setState((s) => ({ revision: s.revision + 1 }))),
  ]);
  useNudge.setState(await api.boot());
}

let hide = 0;
export function say(message: unknown) {
  useNudge.setState({ message: String(message) });
  clearTimeout(hide);
  hide = window.setTimeout(() => useNudge.setState({ message: null }), 6000);
}

/** Runs an action and shows its error, if any. Resolves to whether it worked. */
export const attempt = (p: Promise<unknown>) => p.then(() => true, (e) => (say(e), false));

let saving = 0;
export function saveSettings(patch: Partial<Settings>) {
  const before = useNudge.getState().settings;
  if (!before) return;
  // Show it at once; write once a slider settles.
  useNudge.setState({ settings: { ...before, ...patch } });
  clearTimeout(saving);
  saving = window.setTimeout(async () => {
    const now = useNudge.getState().settings;
    if (now && !(await attempt(api.saveSettings(now)))) useNudge.setState((await api.boot()));
  }, 150);
}

export const useSettings = () => useNudge((s) => s.settings) as Settings; // windows render after connect()

export function useQuery<T>(run: () => Promise<T>, deps: unknown[] = []) {
  const revision = useNudge((s) => s.revision);
  const [state, set] = useState<{ data?: T; error?: string }>({});
  const [again, retry] = useState(0);
  useEffect(() => {
    let live = true;
    run().then(
      (data) => live && set({ data }),
      (e) => live && set({ error: String(e) }),
    );
    return () => {
      live = false;
    };
  }, [revision, again, ...deps]);
  return { ...state, retry: () => retry((n) => n + 1) };
}
