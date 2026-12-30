import { Blocking } from "../components/Blocking";
import { Behaviour, Looks } from "../components/CompanionSettings";
import { FocusSettings } from "../components/FocusSettings";
import { Choice, Confirm, Page, Panel, Switch } from "../components/ui";
import { api } from "../lib/api";
import { attempt, saveSettings, say, useNudge, useQuery, useSettings } from "../lib/store";
import { useState } from "react";
import { useRoute } from "../windows/Main";

const TABS = [
  { id: "general", name: "General" }, { id: "companion", name: "Companion" }, { id: "focus", name: "Focus" },
  { id: "blocking", name: "Blocking" }, { id: "privacy", name: "Privacy and data" },
];

export default function Settings() {
  const [, tab = "general"] = useRoute();
  return (
    <Page title="Settings">
      <div className="mb-5 flex">
        <Choice label="Section" value={tab} options={TABS} onChange={(t) => { location.hash = `/settings/${t}`; }} />
      </div>
      <div className="max-w-3xl">
        {tab === "general" && <General />}
        {tab === "companion" && <div className="grid gap-5"><Panel title="Looks"><Looks /></Panel><Panel title="On your desktop"><Behaviour /></Panel></div>}
        {tab === "focus" && <Panel title="Sessions"><FocusSettings /></Panel>}
        {tab === "blocking" && <Blocking />}
        {tab === "privacy" && <Privacy />}
      </div>
    </Page>
  );
}

function General() {
  const s = useSettings();
  return (
    <Panel>
      <div className="divide-y divide-rule">
        <div className="flex min-h-14 items-center justify-between gap-6 pb-2">
          <label htmlFor="name">What should I call you?</label>
          <input id="name" name="name" className="field !w-56" maxLength={40} autoComplete="given-name" defaultValue={s.name} onBlur={(e) => saveSettings({ name: e.target.value })} />
        </div>
        <div className="flex min-h-14 flex-wrap items-center justify-between gap-3 py-2">
          <span>Theme</span>
          <Choice label="Theme" value={s.theme} onChange={(theme) => saveSettings({ theme })}
            options={[{ id: "system", name: "Match Windows" }, { id: "light", name: "Light" }, { id: "dark", name: "Dark" }]} />
        </div>
        <Switch label="Open when Windows starts" checked={s.launchAtStartup} onChange={(launchAtStartup) => saveSettings({ launchAtStartup })} />
        <Switch label="Start in the tray" hint="The dashboard stays closed until you open it" checked={s.startMinimized} onChange={(startMinimized) => saveSettings({ startMinimized })} />
        <Switch label="Keep running in the tray when closed" checked={s.minimizeToTray} onChange={(minimizeToTray) => saveSettings({ minimizeToTray })} />
        <Switch label="Notifications" checked={s.notifications} onChange={(notifications) => saveSettings({ notifications })} />
        <Switch label="Sound when a timer ends" hint="A chime, unless your companion is there to say so" checked={s.sounds} onChange={(sounds) => saveSettings({ sounds })} />
        <Switch label="Weekly recap" hint="Your companion tells you on Sunday evening" checked={s.weeklyRecap} onChange={(weeklyRecap) => saveSettings({ weeklyRecap })} />
        <Switch label="Get updates automatically" hint="Asks GitHub for a newer version once a day" checked={s.autoUpdate} onChange={(autoUpdate) => saveSettings({ autoUpdate })} />
        <Version />
        <div className="flex min-h-14 items-center justify-between gap-6 pt-2">
          <span>First-time setup</span>
          <button type="button" className="btn btn-plain" onClick={() => saveSettings({ onboarded: false })}>Run again</button>
        </div>
      </div>
    </Panel>
  );
}

function Version() {
  const { version, update } = useNudge();
  const [busy, setBusy] = useState(false);
  async function check() {
    setBusy(true);
    await attempt(api.checkUpdate().then((v) => { if (!v) say("You have the newest version."); }));
    setBusy(false);
  }
  return (
    <div className="flex min-h-14 items-center justify-between gap-6 pt-2">
      <span>Version {version}{update && <span className="block text-sm text-muted">Version {update} is ready to install</span>}</span>
      {update
        ? <button type="button" className="btn btn-primary" onClick={() => attempt(api.installUpdate())}>Restart to update</button>
        : <button type="button" className="btn btn-plain" disabled={busy} onClick={check}>{busy ? "Checking" : "Check now"}</button>}
    </div>
  );
}

function Privacy() {
  const where = useQuery(api.dataLocation).data;
  return (
    <div className="grid gap-5">
      <Panel title="What Nudge keeps">
        <p className="text-muted">Everything stays in one file on this computer. Nudge never records your screen, your keys or the pages you visit. When something is blocked, it saves the rule that matched and the time. The only thing it does online is look for updates on GitHub, which you can turn off under General.</p>
        {where && <p className="mt-3 text-sm break-all select-text">{where}</p>}
        <div className="mt-4 flex flex-wrap gap-2">
          <button type="button" className="btn btn-plain" onClick={() => attempt(api.exportData().then((p) => { if (p) say(`Saved to ${p}`); }))}>Export as JSON</button>
          <Confirm ask="Replace everything with an export" onConfirm={() => attempt(api.restoreData().then((p) => { if (p) say(`Restored. What was here before is in ${p}`); }))}>Restore an export</Confirm>
        </div>
      </Panel>
      <Panel title="Start over">
        <div className="divide-y divide-rule">
          <div className="flex flex-wrap items-center justify-between gap-3 pb-4">
            <span>Clear history<span className="block text-sm text-muted">Removes sessions and blocked distractions. Level and achievements stay.</span></span>
            <Confirm ask="Clear history for good" onConfirm={() => attempt(api.clearData("history"))}>Clear history</Confirm>
          </div>
          <div className="flex flex-wrap items-center justify-between gap-3 pt-4">
            <span>Reset statistics<span className="block text-sm text-muted">Also resets your level and achievements. Tasks and settings stay.</span></span>
            <Confirm ask="Reset everything above" onConfirm={() => attempt(api.clearData("statistics"))}>Reset statistics</Confirm>
          </div>
        </div>
      </Panel>
    </div>
  );
}
