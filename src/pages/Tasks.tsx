import { Check, Pencil, Play, Plus, Trash2, X } from "lucide-react";
import { useState } from "react";
import { Choice, Confirm, Loaded, Page, Panel } from "../components/ui";
import { api, type Task, type TaskInput } from "../lib/api";
import { duration, plural } from "../lib/format";
import { attempt, useNudge, useQuery, useSettings } from "../lib/store";

const PRIORITY = ["Low", "Normal", "High"];

export default function Tasks() {
  const s = useSettings();
  const q = useQuery(api.tasks);
  const [editing, setEditing] = useState<TaskInput | null>(null);
  const [view, setView] = useState<"open" | "done">("open");
  const blank: TaskInput = { id: null, title: "", description: "", category: s.defaultCategory, priority: 1, estimate_min: null };
  return (
    <Page title="Tasks" aside={
      <div className="flex flex-wrap gap-3">
        <Choice label="Show" value={view} onChange={setView} options={[{ id: "open", name: "To do" }, { id: "done", name: "Done" }]} />
        <button type="button" className="btn btn-primary" onClick={() => setEditing(blank)}><Plus size={16} /> New task</button>
      </div>
    }>
      {editing && editing.id === null && <div className="mb-5"><Editor task={editing} close={() => setEditing(null)} /></div>}
      <Loaded q={q} height={320}>
        {(all) => {
          const list = all.filter((t) => !t.done_at === (view === "open"));
          if (!list.length)
            return <Panel><p className="text-muted">{view === "open" ? "Nothing to do. Add a task to track the time you spend on it." : "Tasks you finish will collect here."}</p></Panel>;
          return (
            <ul className="panel divide-y divide-rule !py-2">
              {list.map((t) => (
                <li key={t.id} className="py-1">
                  {editing?.id === t.id ? <Editor task={editing} close={() => setEditing(null)} /> : <Row t={t} edit={() => setEditing(t)} />}
                </li>
              ))}
            </ul>
          );
        }}
      </Loaded>
      <Categories />
    </Page>
  );
}

function Row({ t, edit }: { t: Task; edit: () => void }) {
  const active = useNudge((n) => n.timer?.session?.taskId === t.id);
  const spent = t.estimate_min ? `${duration(t.spent_secs)} of ${duration(t.estimate_min * 60)}` : t.spent_secs ? duration(t.spent_secs) : "";
  return (
    <div className="flex min-h-14 flex-wrap items-center gap-x-4 gap-y-1">
      <button type="button" role="checkbox" aria-checked={!!t.done_at} aria-label={`Done: ${t.title}`} onClick={() => attempt(api.taskDone(t.id, !t.done_at))}
        className={`relative grid size-5 shrink-0 place-items-center rounded-md border before:absolute before:-inset-3 ${t.done_at ? "border-board bg-board text-board-type" : "border-field hover:border-ink"}`}>
        {!!t.done_at && <Check size={14} strokeWidth={3} />}
      </button>
      <div className="min-w-40 flex-1">
        <p className={`break-words ${t.done_at ? "text-muted line-through" : "font-medium"}`}>{t.title}</p>
        {t.description && <p className="line-clamp-2 text-sm text-muted">{t.description}</p>}
      </div>
      <span className="text-sm text-muted">{t.category}</span>
      {t.priority !== 1 && <span className={`text-sm ${t.priority === 2 ? "font-medium" : "text-muted"}`}>{PRIORITY[t.priority]} priority</span>}
      <span className="num text-sm text-muted">{spent}</span>
      <span className="flex items-center">
        {!t.done_at && (
          <button type="button" className="btn btn-quiet" disabled={active} aria-label={`Focus on ${t.title}`} title={active ? "In session" : "Focus on this"}
            onClick={async () => { if (await attempt(api.start("pomodoro", t.category, t.id))) location.hash = "/dashboard"; }}><Play size={16} /></button>
        )}
        <button type="button" className="btn btn-quiet" aria-label={`Edit ${t.title}`} title="Edit" onClick={edit}><Pencil size={16} /></button>
        <Confirm className="btn btn-quiet" label={`Delete ${t.title}`} ask="Delete task" onConfirm={() => attempt(api.deleteTask(t.id))}><Trash2 size={16} /></Confirm>
      </span>
    </div>
  );
}

function Editor({ task, close }: { task: TaskInput; close: () => void }) {
  const [t, set] = useState(task);
  const categories = useQuery(api.categories).data ?? [];
  const patch = (p: Partial<TaskInput>) => set({ ...t, ...p });
  return (
    <form className={task.id === null ? "panel" : "py-3"} aria-label={task.id === null ? "New task" : "Edit task"}
      onSubmit={async (e) => { e.preventDefault(); if (await attempt(api.saveTask(t))) close(); }}
      onKeyDown={(e) => e.key === "Escape" && close()}>
      <label className="label" htmlFor="title">Title</label>
      <input id="title" name="title" className="field" autoFocus required maxLength={200} autoComplete="off" value={t.title} onChange={(e) => patch({ title: e.target.value })} />
      <label className="label mt-4" htmlFor="description">Notes</label>
      <textarea id="description" name="description" className="field" rows={2} maxLength={2000} value={t.description} onChange={(e) => patch({ description: e.target.value })} />
      <div className="mt-4 grid grid-cols-3 gap-4 max-sm:grid-cols-1">
        <div>
          <label className="label" htmlFor="category">Category</label>
          <select id="category" className="field" value={t.category} onChange={(e) => patch({ category: e.target.value })}>
            {!categories.some((c) => c.name === t.category) && <option>{t.category}</option>}
            {categories.map((c) => <option key={c.id}>{c.name}</option>)}
          </select>
        </div>
        <div>
          <label className="label" htmlFor="priority">Priority</label>
          <select id="priority" className="field" value={t.priority} onChange={(e) => patch({ priority: Number(e.target.value) })}>
            {PRIORITY.map((p, i) => <option key={p} value={i}>{p}</option>)}
          </select>
        </div>
        <div>
          <label className="label" htmlFor="estimate">Estimate in minutes</label>
          <input id="estimate" type="number" inputMode="numeric" min={1} max={6000} className="field num" value={t.estimate_min ?? ""}
            onChange={(e) => patch({ estimate_min: e.target.value ? Math.trunc(e.target.valueAsNumber) : null })} />
        </div>
      </div>
      <div className="mt-5 flex gap-2">
        <button type="submit" className="btn btn-primary">{task.id === null ? "Add task" : "Save"}</button>
        <button type="button" className="btn btn-quiet" onClick={close}>Cancel</button>
      </div>
    </form>
  );
}

function Categories() {
  const list = useQuery(api.categories).data ?? [];
  const rules = useQuery(api.rules).data ?? [];
  const [name, setName] = useState("");
  const ask = (category: string) => {
    const n = rules.filter((r) => r.category === category).length;
    return n ? `Remove with ${plural(n, "blocking rule")}` : "Remove";
  };
  return (
    <Panel title="Categories" className="mt-5">
      <ul className="mb-4 flex flex-wrap gap-2">
        {list.map((c) => (
          <li key={c.id} className="flex min-h-9 items-center gap-1 rounded-lg bg-sunken px-3 text-sm">
            {c.name}
            {!c.builtin && (
              <Confirm className="relative -mr-1 grid size-6 place-items-center rounded-md text-muted before:absolute before:-inset-2 hover:text-ink" label={`Remove ${c.name}`} ask={ask(c.name)}
                onConfirm={() => attempt(api.deleteCategory(c.name))}><X size={14} /></Confirm>
            )}
          </li>
        ))}
      </ul>
      <form className="flex max-w-sm gap-2" onSubmit={async (e) => { e.preventDefault(); if (await attempt(api.addCategory(name))) setName(""); }}>
        <input className="field" aria-label="New category" placeholder="New category" required maxLength={40} autoComplete="off" value={name} onChange={(e) => setName(e.target.value)} />
        <button type="submit" className="btn btn-plain">Add</button>
      </form>
    </Panel>
  );
}
