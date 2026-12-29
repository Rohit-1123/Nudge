import type { Kind } from "./api";

export const KINDS: Record<Kind, string> = {
  pomodoro: "Pomodoro",
  deep: "Deep work",
  custom: "Custom",
  short_break: "Short break",
  long_break: "Long break",
};
export const isBreak = (k: Kind) => k === "short_break" || k === "long_break";

export function clock(ms: number) {
  const s = Math.max(0, Math.ceil(ms / 1000));
  const pad = (n: number) => String(n).padStart(2, "0");
  const h = Math.floor(s / 3600);
  return `${h ? `${h}:` : ""}${pad(Math.floor(s / 60) % 60)}:${pad(s % 60)}`;
}
export function duration(secs: number) {
  const m = Math.round(secs / 60);
  if (m < 60) return `${m}m`;
  return m % 60 ? `${Math.floor(m / 60)}h ${m % 60}m` : `${m / 60}h`;
}
/** Local calendar day as YYYY-MM-DD, `offset` days from today. */
export function day(offset = 0) {
  const d = new Date();
  d.setDate(d.getDate() + offset);
  return iso(d);
}
export const iso = (d: Date) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
export const parse = (day: string) => new Date(`${day}T00:00`);
export const show = (d: Date, o: Intl.DateTimeFormatOptions) => d.toLocaleDateString(undefined, o);
export const time = (unix: number) =>
  new Date(unix * 1000).toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" });
export const plural = (n: number, one: string) => `${n} ${one}${n === 1 ? "" : "s"}`;
