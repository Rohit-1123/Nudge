import { useEffect, useRef, useState } from "react";
import { furOf } from "../characters";
import { api, type Paw } from "../lib/api";

// Milliseconds: wind up, stretch, press, pull back.
const WIND = 180, REACH = 380, HOLD = 170, BACK = 420;

const outBack = (t: number, k: number) => 1 + (k + 1) * (t - 1) ** 3 + k * (t - 1) ** 2;
const inOut = (t: number) => (t < 0.5 ? 4 * t ** 3 : 1 - (-2 * t + 2) ** 3 / 2);

/** How far along the line the paw is; slightly negative while winding up. */
function extent(ms: number, k: number) {
  if (ms < WIND) return -0.05 * k * Math.sin((ms / WIND) * Math.PI);
  if (ms < WIND + REACH) return outBack((ms - WIND) / REACH, 0.9 * k);
  if (ms < WIND + REACH + HOLD) return 1;
  return 1 - inOut(Math.min(1, (ms - WIND - REACH - HOLD) / BACK));
}

export default function Overlay() {
  const [paw, setPaw] = useState<Paw | null>(null);
  const arm = useRef<SVGPathElement>(null);
  const edge = useRef<SVGPathElement>(null);
  const hand = useRef<SVGGElement>(null);
  const burst = useRef<SVGGElement>(null);

  useEffect(() => {
    api.paw().then((p) => (p ? setPaw(p) : api.pawDone()), () => api.pawDone());
  }, []);

  useEffect(() => {
    if (!paw) return;
    const { from: [x0, y0], to: [x1, y1], intensity: k, scale } = paw;
    const dx = x1 - x0, dy = y1 - y0, length = Math.hypot(dx, dy) || 1;
    let frame = 0, landed = false, begun = 0;
    const draw = (now: number) => {
      begun ||= now;
      const ms = now - begun;
      const e = extent(ms, k);
      const x = x0 + dx * e, y = y0 + dy * e;
      // The arm sags to one side, straightens at full stretch and thins as it lengthens.
      const bend = Math.sin(Math.min(1, Math.max(0, e)) * Math.PI) * Math.min(120, length * 0.18) * k;
      const cx = (x0 + x) / 2 - (dy / length) * bend, cy = (y0 + y) / 2 + (dx / length) * bend;
      const d = `M${x0} ${y0} Q${cx} ${cy} ${x} ${y}`;
      const width = (30 - 9 * Math.min(1, Math.max(0, e) * (length / 900))) * scale;
      arm.current?.setAttribute("d", d);
      arm.current?.setAttribute("stroke-width", String(width));
      edge.current?.setAttribute("d", d);
      edge.current?.setAttribute("stroke-width", String(width + 4));
      const pressed = ms > WIND + REACH && ms < WIND + REACH + HOLD;
      const angle = (Math.atan2(y - cy, x - cx) * 180) / Math.PI + 90;
      hand.current?.setAttribute("transform", `translate(${x} ${y}) rotate(${e > 0.02 ? angle : 0}) scale(${scale * (pressed ? 1.14 : 1)})`);

      const since = ms - WIND - REACH;
      if (since >= 0 && !landed) {
        landed = true;
        void api.pawLanded();
      }
      const b = Math.min(1, Math.max(0, since / 320));
      burst.current?.setAttribute("transform", `translate(${x1} ${y1}) scale(${scale * (0.7 + b * 0.7)})`);
      burst.current?.setAttribute("opacity", String(since < 0 ? 0 : 1 - b));

      if (ms < WIND + REACH + HOLD + BACK) frame = requestAnimationFrame(draw);
      else void api.pawDone();
    };
    frame = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(frame);
  }, [paw]);

  if (!paw) return null;
  return (
    <svg className="fixed inset-0 h-screen w-screen" data-fur={furOf(paw.character, paw.variant)} aria-hidden="true">
      <path ref={edge} fill="none" stroke="var(--fur-2)" strokeLinecap="round" />
      <path ref={arm} fill="none" stroke="var(--fur)" strokeLinecap="round" />
      <g ref={burst} opacity="0" stroke="var(--cloth)" strokeWidth="5" strokeLinecap="round">
        {[0, 45, 90, 135, 180, 225, 270, 315].map((a) => <path key={a} d="M0 -44V-60" transform={`rotate(${a})`} />)}
      </g>
      <g ref={hand}>
        <ellipse rx="27" ry="25" fill="var(--belly)" stroke="var(--fur-2)" strokeWidth="2" />
        <ellipse cy="6" rx="10" ry="8" fill="var(--blush)" />
        <circle cx="-14" cy="-7" r="4.6" fill="var(--blush)" />
        <circle cx="-5" cy="-14" r="4.6" fill="var(--blush)" />
        <circle cx="5" cy="-14" r="4.6" fill="var(--blush)" />
        <circle cx="14" cy="-7" r="4.6" fill="var(--blush)" />
      </g>
    </svg>
  );
}
