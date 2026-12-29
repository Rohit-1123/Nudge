import { FolderOpen, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api, type BlockMode, type Rule } from "../lib/api";
import { plural } from "../lib/format";
import { attempt, saveSettings, useQuery, useSettings } from "../lib/store";
import { Choice, Confirm, Loaded, Panel, Switch } from "./ui";

const MODES: Record<BlockMode, string> = {
  gentle: "Your companion objects, and nothing is closed.",
  normal: "The paw reaches over, then the tab or window closes.",
  strict: "Distractions close at once. The paw follows.",
};

export function Blocking() {
  const s = useSettings();
  const rules = useQuery(api.rules);
  return (
    <div className="grid gap-5">
      <Panel title="When something distracting opens">
        <Choice label="Blocking mode" value={s.blockMode} onChange={(blockMode) => saveSettings({ blockMode })}
          options={[{ id: "gentle", name: "Gentle" }, { id: "normal", name: "Normal" }, { id: "strict", name: "Strict" }]} />
        <p className="mt-3 text-muted">{MODES[s.blockMode]}</p>
        <div className="mt-2">
          <Switch label="Show a reminder page instead of closing the tab" checked={s.redirect} onChange={(redirect) => saveSettings({ redirect })} />
        </div>
      </Panel>
      <Browser />
      <Loaded q={rules} height={320}>
        {(all) => (
          <>
            <RuleList title="Blocked websites" kind="site" allow={false} rules={all} placeholder="youtube.com"
              empty="No websites yet. Add one, or start with the usual suspects."
              aside={<button type="button" className="btn btn-plain" onClick={() => attempt(api.importRules())}>Add common sites</button>} />
            <RuleList title="Always allowed websites" kind="site" allow rules={all} placeholder="youtube.com/playlist"
              empty="An allowed address wins over a blocked one, such as one playlist on a blocked site." />
            <RuleList title="Blocked apps" kind="app" allow={false} rules={all} placeholder="steam.exe"
              empty="No apps yet. Nudge asks an app to close, so you can still save your work." />
          </>
        )}
      </Loaded>
    </div>
  );
}

function Browser() {
  const q = useQuery(api.bridge);
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    const off = listen("bridge", q.retry);
    return () => void off.then((f) => f());
  }, []);
  const b = q.data;
  return (
    <Panel title="Browser extension">
      <p role="status">{b?.error ?? (b?.browsers ? `${plural(b.browsers, "browser")} connected.` : "No browser connected. Website blocking needs the extension.")}</p>
      <ol className="mt-3 list-decimal space-y-1 pl-5 text-muted">
        <li>Open your browser’s extensions page and turn on developer mode.</li>
        <li>Choose Load unpacked and pick the extension folder.</li>
        <li>Click the Nudge icon in the browser and paste the pairing code.</li>
      </ol>
      <div className="mt-4 flex flex-wrap gap-2">
        <button type="button" className="btn btn-plain" onClick={() => attempt(api.openExtensionFolder())}><FolderOpen size={16} /> Extension folder</button>
        <button type="button" className="btn btn-plain" disabled={!b} onClick={async () => {
          if (b && await attempt(navigator.clipboard.writeText(b.token))) {
            setCopied(true);
            setTimeout(() => setCopied(false), 2000);
          }
        }}>{copied ? "Copied" : "Copy pairing code"}</button>
        <Confirm className="btn btn-quiet" ask="Disconnect browsers and replace it" onConfirm={() => attempt(api.newToken()).then(q.retry)}>New code</Confirm>
      </div>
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
