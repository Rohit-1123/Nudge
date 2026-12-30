import { invoke } from "@tauri-apps/api/core";
import type { Ambience } from "./ambience";

export type Kind = "pomodoro" | "deep" | "custom" | "short_break" | "long_break";
export type BlockMode = "gentle" | "normal" | "strict";

export interface Session {
  kind: Kind;
  category: string;
  taskId: number | null;
  startedAt: number;
  plannedMs: number;
  elapsedMs: number;
  running: boolean;
}
export interface Timer {
  session: Session | null;
  cycle: number;
  /** The local day `cycle` was counted on; it starts again each day. */
  cycleDay: string;
  lastFocus: Session | null;
  next: Kind | null;
  recovered: boolean;
}
export interface Settings {
  name: string;
  theme: "system" | "light" | "dark";
  launchAtStartup: boolean;
  minimizeToTray: boolean;
  startMinimized: boolean;
  notifications: boolean;
  sounds: boolean;
  autoUpdate: boolean;
  voice: boolean;
  volume: number;
  ambience: Ambience;
  ambienceVolume: number;
  weeklyRecap: boolean;
  onboarded: boolean;
  character: string;
  variant: string;
  accessory: string;
  size: number;
  opacity: number;
  showCompanion: boolean;
  onlyDuringFocus: boolean;
  alwaysOnTop: boolean;
  clickThrough: boolean;
  showTimer: boolean;
  animations: boolean;
  intensity: number;
  pomodoroMin: number;
  deepMin: number;
  shortBreakMin: number;
  longBreakMin: number;
  customMin: number;
  sessionsBeforeLong: number;
  autoBreak: boolean;
  autoNext: boolean;
  awayCheck: boolean;
  dailyGoalMin: number;
  defaultCategory: string;
  blockMode: BlockMode;
  redirect: boolean;
  snoozes: number;
}
export interface TaskInput {
  id: number | null;
  title: string;
  description: string;
  category: string;
  priority: number;
  estimate_min: number | null;
}
export interface Task extends TaskInput {
  id: number;
  created_at: number;
  done_at: number | null;
  spent_secs: number;
}
export interface Category { id: number; name: string; builtin: number }
export interface Rule { id: number; kind: "site" | "app"; pattern: string; allow: boolean; category: string | null; enabled: boolean }
export interface DaySecs { day: string; secs: number }
export interface Reward { xp: number; level: number; from: number; to: number }
export interface Dashboard {
  todaySecs: number;
  todaySessions: number;
  todayBlocked: number;
  streak: number;
  longest: number;
  week: DaySecs[];
  recent: { type: "session" | "distraction" | "task"; at: number; label: string; secs: number; flag: number; count: number }[];
  reward: Reward;
}
export interface Analytics {
  today: number;
  week: number;
  month: number;
  streak: number;
  longest: number;
  secs: number;
  completed: number;
  average: number;
  blocked: number;
  tasksDone: number;
  tasksOpen: number;
  days: DaySecs[];
  categories: { name: string; secs: number }[];
  targets: { target: string; kind: string; count: number }[];
  best: DaySecs | null;
  heatmap: DaySecs[];
  history: { id: number; kind: Kind; category: string; task: string | null; started_at: number; focus_secs: number; planned_secs: number; completed: number }[];
}
export interface Recap {
  from: string;
  to: string;
  secs: number;
  previous: number;
  sessions: number;
  tasksDone: number;
  days: DaySecs[];
  best: DaySecs | null;
  category: { name: string; secs: number } | null;
  target: { target: string; count: number } | null;
}
export interface Achievement { id: string; name: string; how: string; target: number; progress: number; unlockedAt: number | null }
export interface Rewards { reward: Reward; achievements: Achievement[]; streak: number; longest: number }
export interface Bridge { token: string; browsers: number; error: string | null; port: number; folder: string | null; /** Sites are listed but no browser can enforce them. */ blind: boolean }
export interface Paw { from: [number, number]; to: [number, number]; scale: number; character: string; variant: string; intensity: number }

export const api = {
  boot: () => invoke<{ timer: Timer; settings: Settings; version: string; update: string | null }>("boot"),
  checkUpdate: () => invoke<string | null>("update_check"),
  installUpdate: () => invoke<void>("update_install"),
  start: (kind: Kind, category?: string, taskId?: number | null, minutes?: number) =>
    invoke<void>("start", { kind, category, taskId, minutes }),
  setRunning: (running: boolean) => invoke<void>("set_running", { running }),
  stop: () => invoke<void>("stop"),
  extend: () => invoke<void>("extend"),
  /** Calls off whatever Strict mode is waiting to do. */
  stay: () => invoke<void>("stay"),

  tasks: () => invoke<Task[]>("tasks"),
  saveTask: (task: TaskInput) => invoke<number>("task_save", { task }),
  taskDone: (id: number, done: boolean) => invoke<void>("task_done", { id, done }),
  deleteTask: (id: number) => invoke<void>("task_delete", { id }),
  categories: () => invoke<Category[]>("categories"),
  addCategory: (name: string) => invoke<void>("category_add", { name }),
  deleteCategory: (name: string) => invoke<void>("category_delete", { name }),

  rules: () => invoke<Rule[]>("rules_list"),
  addRule: (kind: Rule["kind"], input: string, allow: boolean, category: string | null) =>
    invoke<void>("rule_add", { kind, input, allow, category }),
  toggleRule: (id: number, enabled: boolean) => invoke<void>("rule_toggle", { id, enabled }),
  deleteRule: (id: number) => invoke<void>("rule_delete", { id }),
  importRules: (sites: string[]) => invoke<void>("rules_import", { sites }),
  pickProgram: () => invoke<string | null>("pick_program"),
  bridge: () => invoke<Bridge>("bridge_info"),
  newToken: () => invoke<void>("bridge_new_token"),

  dashboard: () => invoke<Dashboard>("dashboard"),
  analytics: (from: string, to: string) => invoke<Analytics>("analytics", { from, to }),
  recap: (back: number) => invoke<Recap>("recap", { back }),
  snooze: () => invoke<void>("snooze"),
  rewards: () => invoke<Rewards>("rewards_overview"),
  exportData: () => invoke<string | null>("export_data"),
  restoreData: () => invoke<string | null>("restore_data"),
  clearData: (what: "history" | "statistics") => invoke<void>("clear_data", { what }),
  dataLocation: () => invoke<string | null>("data_location"),

  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  companionMoved: () => invoke<boolean>("companion_moved"),
  companionReset: () => invoke<void>("companion_reset"),
  companionMenu: () => invoke<void>("companion_menu"),
  openMain: (page?: string) => invoke<void>("open_main", { page }),
  paw: () => invoke<Paw | null>("paw"),
  pawLanded: () => invoke<void>("paw_landed"),
  pawDone: () => invoke<void>("paw_done"),
  pawPreview: () => invoke<void>("paw_preview"),
};
