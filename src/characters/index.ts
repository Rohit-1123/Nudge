import type { ComponentType } from "react";
import { Cat } from "./Cat";
import { Dog } from "./Dog";
import { CAT, DOG, type Voice } from "./voice";

export type Mood = "idle" | "look" | "tilt" | "sleep" | "annoyed" | "happy" | "celebrate";

/**
 * A character is any component that can show a mood inside a 200 x 200 box.
 * To move one to Rive or Lottie, replace its `View` with a player that maps `mood` to a state
 * machine input; nothing else in the app looks inside. To add one, append it here and add its
 * coats to tokens.css.
 */
export interface Character {
  id: string;
  name: string;
  nature: string;
  variants: { id: string; name: string }[];
  View: ComponentType<{ mood: Mood }>;
  /** The sound for each emotion; a mood left out is silent. */
  voice: Voice;
  /** Moves shared accessories from the cat's head to this one's. */
  fit: string;
}

export const CHARACTERS: [Character, ...Character[]] = [
  {
    id: "cat",
    name: "Cat",
    nature: "Calm, a little judgemental",
    variants: [
      { id: "ash", name: "Ash" },
      { id: "ginger", name: "Ginger" },
      { id: "midnight", name: "Midnight" },
    ],
    View: Cat,
    voice: CAT,
    fit: "",
  },
  {
    id: "dog",
    name: "Dog",
    nature: "Eager, always on your side",
    variants: [
      { id: "biscuit", name: "Biscuit" },
      { id: "cocoa", name: "Cocoa" },
      { id: "snow", name: "Snow" },
    ],
    View: Dog,
    voice: DOG,
    fit: "translate(0 2)",
  },
];

export const ACCESSORIES = [
  { id: "none", name: "Nothing", level: 1 },
  { id: "scarf", name: "Scarf", level: 2 },
  { id: "bow", name: "Bow tie", level: 3 },
  { id: "glasses", name: "Glasses", level: 4 },
  { id: "headphones", name: "Headphones", level: 6 },
  { id: "crown", name: "Crown", level: 10 },
];

export const characterOf = (id: string) => CHARACTERS.find((c) => c.id === id) ?? CHARACTERS[0];

/** The coat token for a character, falling back to its first variant. */
export function furOf(character: string, variant: string) {
  const c = characterOf(character);
  return `${c.id}-${(c.variants.find((v) => v.id === variant) ?? c.variants[0])?.id}`;
}
