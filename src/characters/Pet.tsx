import { Accessory } from "./Accessory";
import { characterOf, furOf, type Mood } from "./index";

interface Props {
  character: string;
  variant: string;
  accessory?: string;
  mood?: Mood;
  animated?: boolean;
  intensity?: number;
  className?: string;
}

export function Pet({ character, variant, accessory = "none", mood = "idle", animated = true, intensity = 1, className }: Props) {
  const c = characterOf(character);
  return (
    <svg
      viewBox="0 0 200 200"
      className={`c-pet ${className ?? ""}`}
      data-fur={furOf(character, variant)}
      data-mood={mood}
      data-still={!animated || undefined}
      style={{ "--k": intensity } as React.CSSProperties}
      role="img"
      aria-label={`${c.name}, ${mood}`}
    >
      <g className="c-all">
        <c.View mood={mood} />
        {/* c-head again, so accessories tilt and nod with the head */}
        <g className="c-head">
          <g transform={c.fit}>
            <Accessory id={accessory} />
          </g>
        </g>
      </g>
      {mood === "sleep" && (
        <g className="c-zzz" fill="none" stroke="var(--fur-2)" strokeWidth="3" strokeLinecap="round" strokeLinejoin="round">
          <path d="M156 40h10l-10 12h10" />
          <path d="M172 18h8l-8 10h8" />
        </g>
      )}
    </svg>
  );
}
