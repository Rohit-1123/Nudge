import { useEffect, useId, useState, type ReactNode } from "react";

export function Page({ title, aside, children }: { title: string; aside?: ReactNode; children: ReactNode }) {
  return (
    <>
      <header className="mb-6 flex min-h-10 flex-wrap items-center justify-between gap-4">
        <h1>{title}</h1>
        {aside}
      </header>
      {children}
    </>
  );
}

export function Panel({ title, aside, className = "", children }: { title?: string; aside?: ReactNode; className?: string; children: ReactNode }) {
  return (
    <section className={`panel ${className}`}>
      {title && (
        <div className="mb-4 flex min-h-6 items-center justify-between gap-3">
          <h2>{title}</h2>
          {aside}
        </div>
      )}
      {children}
    </section>
  );
}

export function Switch({ label, hint, checked, onChange }: { label: string; hint?: string; checked: boolean; onChange: (v: boolean) => void }) {
  return (
    <label className="flex min-h-11 cursor-pointer items-center justify-between gap-6 py-2">
      <span>
        {label}
        {hint && <span className="block text-sm text-muted">{hint}</span>}
      </span>
      <span className="relative shrink-0">
        <input type="checkbox" role="switch" className="peer absolute inset-0 z-10 opacity-0" checked={checked} onChange={(e) => onChange(e.target.checked)} />
        <span className="block h-6 w-10 rounded-full bg-field transition-colors duration-150 peer-checked:bg-board peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-(--color-focus)" />
        <span className="absolute top-1 left-1 size-4 rounded-full bg-surface shadow-knob transition-transform duration-150 peer-checked:translate-x-4" />
      </span>
    </label>
  );
}

export function Choice<T extends string>({ label, value, options, onChange, disabled }: {
  label: string; value: T; options: { id: T; name: string }[]; onChange: (v: T) => void; disabled?: boolean;
}) {
  const name = useId();
  return (
    <div role="radiogroup" aria-label={label} className="flex w-fit max-w-full flex-wrap gap-1 rounded-xl bg-sunken p-1">
      {options.map((o) => (
        <label key={o.id} className={`relative flex h-8 items-center rounded-lg px-3 text-sm font-medium whitespace-nowrap transition-colors duration-150 ${
          value === o.id ? "bg-surface text-ink shadow-knob" : "text-muted hover:text-ink"} ${disabled ? "opacity-55" : ""}
          has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-(--color-focus)`}>
          <input type="radio" name={name} className="absolute inset-0 cursor-pointer opacity-0 disabled:cursor-not-allowed"
            checked={value === o.id} disabled={disabled} onChange={() => onChange(o.id)} />
          {o.name}
        </label>
      ))}
    </div>
  );
}

/** A number that only saves once it is valid, so clearing the box to retype is fine. */
export function NumberField({ value, min, max, onChange, ...rest }: {
  value: number; min: number; max: number; onChange: (v: number) => void; id?: string; "aria-label"?: string;
}) {
  const [text, setText] = useState(String(value));
  useEffect(() => setText(String(value)), [value]);
  return (
    <input {...rest} type="number" inputMode="numeric" className="field num !w-20 text-right" min={min} max={max} value={text}
      onChange={(e) => {
        setText(e.target.value);
        const n = e.target.valueAsNumber;
        if (Number.isInteger(n) && n >= min && n <= max) onChange(n);
      }}
      onBlur={() => setText(String(value))} />
  );
}

export function Minutes({ label, unit = "min", value, min = 1, max = 480, onChange }: {
  label: string; unit?: string; value: number; min?: number; max?: number; onChange: (v: number) => void;
}) {
  const id = useId();
  return (
    <div className="flex min-h-11 items-center justify-between gap-6 py-1">
      <label htmlFor={id}>{label}</label>
      <span className="flex items-center gap-2 text-sm text-muted">
        <NumberField id={id} min={min} max={max} value={value} onChange={onChange} />
        <span className="w-16 whitespace-nowrap">{unit}</span>
      </span>
    </div>
  );
}

export function Slider({ label, value, min, max, onChange }: { label: string; value: number; min: number; max: number; onChange: (v: number) => void }) {
  const id = useId();
  return (
    <div className="flex min-h-11 items-center justify-between gap-6 py-1">
      <label htmlFor={id}>{label}</label>
      <span className="flex items-center gap-3">
        <input id={id} type="range" className="w-40" min={min} max={max} step={0.05} value={value} onChange={(e) => onChange(e.target.valueAsNumber)} />
        <span className="num w-10 text-right text-sm text-muted">{Math.round(value * 100)}%</span>
      </span>
    </div>
  );
}

/** Asks in place instead of opening a dialog. */
export function Confirm({ children, ask, onConfirm, className = "btn btn-plain", label }: {
  children: ReactNode; ask: string; onConfirm: () => void; className?: string; label?: string;
}) {
  const [asking, setAsking] = useState(false);
  if (!asking) return <button type="button" className={className} aria-label={label} title={label} onClick={() => setAsking(true)}>{children}</button>;
  return (
    <span className="inline-flex items-center gap-2">
      <button type="button" autoFocus className="btn btn-plain text-error" onClick={() => { setAsking(false); onConfirm(); }}>{ask}</button>
      <button type="button" className="btn btn-quiet" onClick={() => setAsking(false)}>Keep</button>
    </span>
  );
}

export function Bar({ value, label }: { value: number; label: string }) {
  const v = Math.min(1, Math.max(0, value || 0));
  return (
    <div role="progressbar" aria-label={label} aria-valuenow={Math.round(v * 100)} className="h-2 overflow-hidden rounded-full bg-sunken">
      <div className="h-full origin-left rounded-full bg-accent transition-transform duration-300" style={{ transform: `scaleX(${v})` }} />
    </div>
  );
}

/** Loading and error states for anything that reads the database. */
export function Loaded<T>({ q, height, children }: { q: { data?: T; error?: string; retry: () => void }; height: number; children: (data: T) => ReactNode }) {
  if (q.data !== undefined) return children(q.data);
  if (q.error)
    return (
      <div role="alert" className="panel">
        <p>Couldn’t read your data. {q.error}</p>
        <button type="button" className="btn btn-plain mt-3" onClick={q.retry}>Try again</button>
      </div>
    );
  return <div className="skeleton" style={{ height }} aria-busy="true" aria-label="Loading" />;
}
