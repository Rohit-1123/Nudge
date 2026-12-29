import type { Mood } from "./index";

/**
 * Short tunes instead of animal noises: imitated voices sound eerie, plucked notes sound friendly.
 * Each companion has an instrument and one phrase per emotion. Nothing is recorded, so there are no files to ship.
 */
interface Note {
  /** Seconds from the start. */
  at: number;
  /** MIDI number: 60 is middle C, 12 more is an octave up. */
  key: number;
  /** Slides here just after the note is struck, like a question. */
  to?: number;
  loud?: number;
}
interface Instrument {
  /** How long a note rings, in seconds. */
  ring: number;
  /** Overtones: multiple of the pitch, level, and how long each rings next to the note. */
  overtones: [ratio: number, level: number, ring: number][];
}
export interface Voice {
  instrument: Instrument;
  phrases: Partial<Record<Mood, Note[]>>;
}

export const CAT: Voice = {
  // Music box
  instrument: { ring: 0.9, overtones: [[2, 0.22, 0.6], [4, 0.07, 0.3]] },
  phrases: {
    happy: [{ at: 0, key: 76 }, { at: 0.11, key: 79 }],
    annoyed: [{ at: 0, key: 67 }, { at: 0.17, key: 64, loud: 0.8 }],
    celebrate: [{ at: 0, key: 72 }, { at: 0.1, key: 76 }, { at: 0.2, key: 79 }, { at: 0.34, key: 84 }],
    tilt: [{ at: 0, key: 74, to: 79 }],
    sleep: [{ at: 0, key: 72, loud: 0.35 }, { at: 0.35, key: 67, loud: 0.25 }],
  },
};

export const DOG: Voice = {
  // Marimba: shorter, rounder and lower
  instrument: { ring: 0.45, overtones: [[3.93, 0.14, 0.25]] },
  phrases: {
    happy: [{ at: 0, key: 67 }, { at: 0.12, key: 67, loud: 0.7 }, { at: 0.24, key: 72 }],
    annoyed: [{ at: 0, key: 60 }, { at: 0.15, key: 57, loud: 0.8 }],
    celebrate: [{ at: 0, key: 67 }, { at: 0.11, key: 72 }, { at: 0.22, key: 76 }, { at: 0.33, key: 72, loud: 0.7 }, { at: 0.44, key: 79 }],
    tilt: [{ at: 0, key: 67, to: 72 }],
    sleep: [{ at: 0, key: 67, loud: 0.4 }, { at: 0.3, key: 60, loud: 0.3 }],
  },
};

const hertz = (key: number) => 440 * 2 ** ((key - 69) / 12);

/** Queues one phrase and returns when it falls silent. */
export function schedule(ctx: BaseAudioContext, { instrument, phrases }: Voice, mood: Mood, volume: number) {
  const out = ctx.createGain();
  out.gain.value = volume * 0.4; // leaves room for four ringing notes
  const soften = ctx.createBiquadFilter();
  soften.type = "lowpass";
  soften.frequency.value = 3200;
  soften.connect(out).connect(ctx.destination);

  let end = ctx.currentTime;
  for (const n of phrases[mood] ?? []) {
    const start = ctx.currentTime + 0.03 + n.at;
    for (const [ratio, level, ring] of [[1, 1, 1] as const, ...instrument.overtones]) {
      const osc = ctx.createOscillator(), env = ctx.createGain(), stop = start + instrument.ring * ring;
      osc.frequency.setValueAtTime(hertz(n.key) * ratio, start);
      if (n.to) {
        osc.frequency.setValueAtTime(hertz(n.key) * ratio, start + 0.06);
        osc.frequency.exponentialRampToValueAtTime(hertz(n.to) * ratio, start + 0.18);
      }
      env.gain.setValueAtTime(0, start);
      env.gain.linearRampToValueAtTime(level * (n.loud ?? 1), start + 0.008);
      env.gain.exponentialRampToValueAtTime(0.001, stop);
      osc.connect(env).connect(soften);
      osc.start(start);
      osc.stop(stop);
      end = Math.max(end, stop);
    }
  }
  return end;
}

let stopLast = () => {};

/** Plays one emotion, cutting off the last. The audio device is released as soon as it ends. */
export function speak(voice: Voice, mood: Mood, volume: number) {
  stopLast();
  if (!voice.phrases[mood] || volume <= 0) return;
  const ctx = new AudioContext();
  const close = () => void (ctx.state !== "closed" && ctx.close());
  const timer = setTimeout(close, (schedule(ctx, voice, mood, volume) - ctx.currentTime + 0.3) * 1000);
  stopLast = () => { clearTimeout(timer); close(); };
}
