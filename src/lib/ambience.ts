/** Background sound for focus sessions, generated once as a seamless loop and then left to the audio thread. */
export type Ambience = "none" | "rain" | "waves" | "soft";
export const AMBIENCES: { id: Ambience; name: string }[] = [
  { id: "none", name: "Off" }, { id: "rain", name: "Rain" }, { id: "waves", name: "Waves" }, { id: "soft", name: "Soft noise" },
];

const SECONDS = 12;
const BLEND = 1;

/** One channel of a loop, levelled so every sound is equally loud. */
export function loop(kind: Exclude<Ambience, "none">, rate: number) {
  const length = SECONDS * rate, blend = BLEND * rate;
  const raw = new Float32Array(length + blend);
  let slow = 0, fast = 0, brown = 0, drop = 0, dropLow = 0;
  for (let i = 0; i < raw.length; i++) {
    const white = Math.random() * 2 - 1;
    brown = brown * 0.996 + white * 0.06;
    fast += (white - fast) * 0.3;
    slow += (white - slow) * 0.04;
    if (kind === "soft") raw[i] = brown;
    else if (kind === "rain") {
      // A steady hush with droplets landing on top
      if (Math.random() < 45 / rate) drop = 0.4 + Math.random();
      drop *= 1 - 220 / rate;
      dropLow += (white * drop - dropLow) * 0.25;
      raw[i] = (fast - slow) * 0.5 + brown * 0.25 + dropLow * 0.9;
    } else {
      // Two swells a loop, the second gentler; both start and end at the same height
      const t = (i / length) % 1, swell = Math.sin(t * 2 * Math.PI) ** 2 * (t < 0.5 ? 1 : 0.7);
      raw[i] = brown * (0.35 + swell * 0.5) + (fast - slow) * swell * 0.45;
    }
  }
  // Fade the tail into the head so the join can't be heard.
  const out = raw.slice(0, length);
  for (let i = 0; i < blend; i++) {
    const a = i / blend;
    out[i] = raw[i]! * Math.sqrt(a) + raw[length + i]! * Math.sqrt(1 - a);
  }
  const level = 0.11 / Math.sqrt(out.reduce((sum, x) => sum + x * x, 0) / length);
  return out.map((x) => Math.max(-1, Math.min(1, x * level)));
}

let playing: { kind: Ambience; ctx: AudioContext; gain: GainNode } | null = null;

/** Fades to this sound, or to silence. Calling it again with the same sound only changes the volume. */
export function setAmbience(kind: Ambience, volume: number) {
  if (playing?.kind === kind) {
    playing.gain.gain.setTargetAtTime(volume, playing.ctx.currentTime, 0.1);
    return;
  }
  if (playing) {
    const { ctx, gain } = playing;
    gain.gain.setTargetAtTime(0, ctx.currentTime, 0.3);
    setTimeout(() => void ctx.close(), 1500);
    playing = null;
  }
  if (kind === "none") return;
  const ctx = new AudioContext(), gain = ctx.createGain(), source = ctx.createBufferSource();
  const buffer = ctx.createBuffer(2, SECONDS * ctx.sampleRate, ctx.sampleRate);
  buffer.copyToChannel(loop(kind, ctx.sampleRate), 0);
  buffer.copyToChannel(loop(kind, ctx.sampleRate), 1);
  source.buffer = buffer;
  source.loop = true;
  gain.gain.value = 0;
  gain.gain.setTargetAtTime(volume, ctx.currentTime, 0.6);
  source.connect(gain).connect(ctx.destination);
  source.start();
  playing = { kind, ctx, gain };
}
