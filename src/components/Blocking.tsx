import { Trash2 } from "lucide-react";
import { useState } from "react";
import { api, type BlockMode, type Rule } from "../lib/api";
import { COMMON_SITES } from "../lib/sites";
import { plural } from "../lib/format";
import { attempt, saveSettings, useQuery, useSettings } from "../lib/store";
import { Choice, Confirm, Loaded, Minutes, Panel, Switch } from "./ui";

const MODES: Record<BlockMode, string> = {
  gentle: "Your companion objects, and nothing is closed.",
  normal: "The paw reaches over, then the tab or window closes.",
  strict: "Distractions close at once. Pausing, stopping, quitting or loosening a rule takes 10 seconds, so you can change your mind.",
};

export function Blocking() {
  const s = useSettings();
  const rules = useQuery(api.rules);
  return (
    <div className="grid gap-5">
      <Browser />
      <Panel title="When something distracting opens">
        <Choice label="Blocking mode" value={s.blockMode} onChange={(blockMode) => saveSettings({ blockMode })}
          options={[{ id: "gentle", name: "Gentle" }, { id: "normal", name: "Normal" }, { id: "strict", name: "Strict" }]} />
        <p className="mt-3 text-muted">{MODES[s.blockMode]}</p>
        <div className="mt-2">
          <Switch label="Show a reminder page instead of closing the tab" checked={s.redirect} onChange={(redirect) => saveSettings({ redirect })} />
          {s.blockMode === "normal" && <Minutes label="Five-minute snoozes" unit="a session" min={0} max={5} value={s.snoozes} onChange={(snoozes) => saveSettings({ snoozes })} />}
        </div>
      </Panel>
      <Loaded q={rules} height={320}>
        {(all) => (
          <>
            <RuleList title="Blocked websites" kind="site" allow={false} rules={all} placeholder="youtube.com"
              empty="No websites yet. Add one, or start with the usual suspects."
              aside={<button type="button" className="btn btn-plain" onClick={() => attempt(api.importRules(COMMON_SITES))}>Add common sites</button>} />
            <RuleList title="Always allowed websites" kind="site" allow rules={all} placeholder="youtube.com/watch?v=…"
              empty="An allowed address wins over a blocked one, such as one video on a blocked site." />
            <RuleList title="Blocked apps" kind="app" allow={false} rules={all} placeholder="steam.exe"
              empty="No apps yet. Nudge asks an app to close, so you can still save your work." />
          </>
        )}
      </Loaded>
    </div>
  );
}

function Copy({ text, children }: { text: string; children: string }) {
  const [copied, setCopied] = useState(false);
  return (
    <button type="button" className="btn btn-plain" disabled={!text} onClick={async () => {
      if (await attempt(navigator.clipboard.writeText(text))) {
        setCopied(true);
        setTimeout(() => setCopied(false), 2000);
      }
    }}>{copied ? "Copied" : children}</button>
  );
}

export function ConnectSteps() {
  const b = useQuery(api.bridge).data;
  return (
    <ol className="mt-4 grid gap-4">
      {[
        ["Copy this address, paste it into your browser’s address bar, then turn on Developer mode. Leave it on, or the browser switches Nudge off.",
          <><Copy text="chrome://extensions">Copy for Chrome</Copy><Copy text="edge://extensions">Copy for Edge</Copy></>],
        ["Click Load unpacked, paste this folder into the Folder box, and choose Select Folder.",
          <Copy text={b?.folder ?? ""}>Copy folder</Copy>],
      ].map(([text, buttons], i) => (
        <li key={i} className="grid grid-cols-[1.25rem_minmax(0,1fr)] gap-2">
          <span className="num text-muted">{i + 1}</span>
          <div><p>{text}</p><div className="mt-2 flex flex-wrap gap-2">{buttons}</div></div>
        </li>
      ))}
    </ol>
  );
}

function Browser() {
  const q = useQuery(api.bridge);
  const b = q.data;
  return (
    <Panel title="Connect your browser">
      <p role="status" className={b?.browsers ? "" : "text-muted"}>
        {b?.error ?? (b?.browsers ? `${plural(b.browsers, "browser")} connected. Websites are blocked during focus sessions.` : "Websites aren’t blocked yet. Nudge needs its extension to see your tabs. You do this once per browser.")}
      </p>
      {b && !b.browsers && !b.error && <ConnectSteps />}
      <details className="mt-4">
        <summary className="text-sm text-muted">{b?.browsers ? "Add another browser or replace the code" : "Still not connected?"}</summary>
        {!!b?.browsers && <ConnectSteps />}
        <p className="mt-4 text-sm text-muted">Pairing is automatic, also after you replace the code. If it fails, click the Nudge icon in the browser and paste the pairing code. For private windows, allow the extension in Incognito on its details page.</p>
        <div className="mt-3 flex flex-wrap gap-2">
          <Copy text={b?.token ?? ""}>Copy pairing code</Copy>
          <Confirm className="btn btn-quiet" ask="Replace the code" onConfirm={() => attempt(api.newToken()).then(q.retry)}>New code</Confirm>
        </div>
      </details>
    </Panel>
  );
}

function RuleList({ title, kind, allow, rules, placeholder, empty, aside }: {
  title: string; kind: Rule["kind"]; allow: boolean; rules: Rule[]; placeholder: string; empty: string; aside?: React.ReactNode;
}) {
  const [input, setInput] = useState("");
  const [category, setCategory] = useState("");
  const [error, setError] = useState("");
  const categories = useQuery(api.categories).data ?? [];
  const list = rules.filter((r) => r.kind === kind && r.allow === allow);
  const add = (text: string) =>
    api.addRule(kind, text, allow, category || null).then(() => { setInput(""); setError(""); }, (e) => setError(String(e)));
  return (
    <Panel title={title} aside={aside}>
      <form className="flex flex-wrap gap-2" onSubmit={(e) => { e.preventDefault(); add(input); }}>
        <input className="field !w-auto min-w-40 flex-1" aria-label={`Add to ${title.toLowerCase()}`} aria-invalid={!!error} placeholder={placeholder}
          autoComplete="off" spellCheck={false} value={input} onChange={(e) => { setInput(e.target.value); setError(""); }} />
        <select className="field !w-40" aria-label="Applies to" value={category} onChange={(e) => setCategory(e.target.value)}>
          <option value="">Every session</option>
          {categories.map((c) => <option key={c.id}>{c.name}</option>)}
        </select>
        {kind === "app" && (
          <button type="button" className="btn btn-plain" onClick={() => attempt(api.pickProgram().then((p) => { if (p) return add(p); }))}>Browse</button>
        )}
        <button type="submit" className="btn btn-plain">Add</button>
      </form>
      {error && <p role="alert" className="mt-2 text-sm text-error">{error}</p>}
      {list.length === 0 ? <p className="mt-4 text-muted">{empty}</p> : (
        <ul className="mt-3 divide-y divide-rule">
          {list.map((r) => (
            <li key={r.id} className="flex items-center gap-3">
              <div className="min-w-0 flex-1"><Switch label={r.pattern} hint={r.category ? `Only during ${r.category}` : undefined} checked={r.enabled} onChange={(on) => attempt(api.toggleRule(r.id, on))} /></div>
              <button type="button" className="btn btn-quiet" aria-label={`Remove ${r.pattern}`} title="Remove" onClick={() => attempt(api.deleteRule(r.id))}><Trash2 size={16} /></button>
            </li>
          ))}
        </ul>
      )}
    </Panel>
  );
}
