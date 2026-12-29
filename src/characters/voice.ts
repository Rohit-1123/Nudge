import type { Mood } from "./index";

/**
 * One sound a companion makes, synthesised so there are no audio files to ship.
 * A buzzing source (or breath) is shaped by two moving mouth resonances, which is what makes it an animal and not a beep.
 */
interface Note {
  /** Seconds from the start, and length. */
  at: number;
  dur: number;
  /** Pitch in Hz, gliding evenly through these. */
  pitch: number[];
  /** The two mouth resonances in Hz, gliding the same way. Opening the mouth raises them. */
  mouth: [number, number][];
  /** 0 is all voice, 1 is all breath. */
  breath?: number;
  /** Flutter rate in Hz: purrs, growls and trills. */
  flutter?: number;
  loud?: number;
}
export type Voice = Partial<Record<Mood, Note[]>>;

export const CAT: Voice = {
  // Purr, then a small chirp
  happy: [
    { at: 0, dur: 1, pitch: [85, 95, 85], mouth: [[260, 700]], flutter: 24, loud: 0.8 },
    { at: 0.95, dur: 0.22, pitch: [520, 760], mouth: [[600, 1500], [900, 2000]], loud: 0.5 },
  ],
  // Low grumble into a hiss
  annoyed: [
    { at: 0, dur: 0.45, pitch: [300, 250, 190], mouth: [[500, 1200], [420, 1000]], flutter: 32, loud: 0.8 },
    { at: 0.42, dur: 0.5, pitch: [200], mouth: [[3200, 6000], [2800, 5200]], breath: 1, loud: 0.7 },
  ],
  // Trill, then a proud meow
  celebrate: [
    { at: 0, dur: 0.28, pitch: [480, 820], mouth: [[600, 1500], [800, 1900]], flutter: 26, loud: 0.7 },
    { at: 0.36, dur: 0.6, pitch: [560, 860, 780, 500], mouth: [[400, 1400], [1050, 2100], [950, 1700], [450, 950]] },
  ],
  // "Mrrp?"
  tilt: [{ at: 0, dur: 0.3, pitch: [380, 430, 700], mouth: [[420, 1100], [800, 1900]], flutter: 22, loud: 0.7 }],
  sleep: [{ at: 0, dur: 1.2, pitch: [80], mouth: [[500, 1100], [300, 700]], breath: 0.9, loud: 0.15 }],
};

const bark = (at: number, pitch: number, loud = 1): Note[] => [
  { at, dur: 0.17, pitch: [pitch, pitch * 1.25, pitch * 0.6], mouth: [[500, 1100], [950, 1700], [450, 1000]], breath: 0.25, loud },
];

export const DOG: Voice = {
  happy: [...bark(0, 330, 0.8), ...bark(0.26, 370, 0.8)],
  // Growl, then one firm bark
  annoyed: [{ at: 0, dur: 0.65, pitch: [90, 105, 95], mouth: [[320, 900], [420, 1100]], flutter: 29, loud: 0.9 }, ...bark(0.68, 240)],
  celebrate: [...bark(0, 420, 0.8), ...bark(0.2, 470, 0.9), ...bark(0.4, 440, 0.8), ...bark(0.72, 380)],
  // A short questioning whine
  tilt: [{ at: 0, dur: 0.5, pitch: [620, 900, 780], mouth: [[700, 1600], [900, 2000]], breath: 0.1, loud: 0.5 }],
  sleep: [{ at: 0, dur: 1.3, pitch: [70], mouth: [[600, 1200], [260, 650]], breath: 0.9, loud: 0.18 }],
};

export function schedule(ctx: BaseAudioContext, notes: Note[], volume: number) {
  const out = ctx.createGain();
  out.gain.value = volume;
  // Catches overlapping notes before they distort.
  const limit = ctx.createDynamicsCompressor();
  out.connect(limit).connect(ctx.destination);

  const noise = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate);
  const samples = noise.getChannelData(0);
  for (let i = 0; i < samples.length; i++) samples[i] = Math.random() * 2 - 1;

  let end = 0;
  for (const n of notes) {
    const start = ctx.currentTime + 0.03 + n.at, stop = start + n.dur, breath = n.breath ?? 0;
    const glide = (p: AudioParam, points: number[]) => {
      p.setValueAtTime(points[0]!, start);
      points.slice(1).forEach((v, i) => p.linearRampToValueAtTime(v, start + (n.dur * (i + 1)) / (points.length - 1)));
    };
    const env = ctx.createGain();
    env.gain.setValueAtTime(0, start);
    env.gain.linearRampToValueAtTime(n.loud ?? 1, start + (breath > 0.5 ? n.dur * 0.35 : Math.min(0.05, n.dur / 4)));
    env.gain.setValueAtTime(n.loud ?? 1, start + n.dur * 0.55);
    env.gain.linearRampToValueAtTime(0, stop);
    env.connect(out);

    const throat = ctx.createGain();
    if (n.flutter) {
      const lfo = ctx.createOscillator(), depth = ctx.createGain();
      lfo.frequency.value = n.flutter;
      depth.gain.value = 0.45;
      throat.gain.value = 0.55;
      lfo.connect(depth).connect(throat.gain);
      lfo.start(start);
      lfo.stop(stop);
    }
    for (const which of [0, 1] as const) {
      const f = ctx.createBiquadFilter();
      f.type = "bandpass";
      f.Q.value = breath > 0.5 ? 1.2 : 4;
      glide(f.frequency, n.mouth.map((m) => m[which]));
      const level = ctx.createGain();
      level.gain.value = which ? 1 : 1.8;
      throat.connect(f).connect(level).connect(env);
    }
    if (breath < 1) {
      const osc = ctx.createOscillator(), g = ctx.createGain();
      osc.type = "sawtooth";
      g.gain.value = 1 - breath;
      glide(osc.frequency, n.pitch);
      osc.connect(g).connect(throat);
      osc.start(start);
      osc.stop(stop);
    }
    if (breath > 0) {
      const src = ctx.createBufferSource(), g = ctx.createGain();
      src.buffer = noise;
      src.loop = true;
      g.gain.value = breath;
      src.connect(g).connect(throat);
      src.start(start);
      src.stop(stop);
    }
    end = Math.max(end, stop);
  }
  return end;
}

let stopLast = () => {};

/** Plays one emotion, cutting off the last. The audio device is released as soon as it ends. */
export function speak(voice: Voice, mood: Mood, volume: number) {
  stopLast();
  const notes = voice[mood];
  if (!notes || volume <= 0) return;
  const ctx = new AudioContext();
  const close = () => void (ctx.state !== "closed" && ctx.close());
  const timer = setTimeout(close, (schedule(ctx, notes, volume) - ctx.currentTime + 0.3) * 1000);
  stopLast = () => { clearTimeout(timer); close(); };
}
