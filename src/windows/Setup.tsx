import { useState } from "react";
import { CHARACTERS } from "../characters";
import { Pet } from "../characters/Pet";
import { ConnectSteps } from "../components/Blocking";
import { api } from "../lib/api";
import { attempt, saveSettings, useQuery, useSettings } from "../lib/store";
import { COMMON_SITES } from "../lib/sites";

/** Shown once, before the dashboard. Everything here can be changed later in Settings. */
export function Setup() {
  const s = useSettings();
  const [step, setStep] = useState(0);
  const [sites, setSites] = useState(COMMON_SITES);
  const [chosen, setChosen] = useState(COMMON_SITES);
  const [extra, setExtra] = useState("");
  const connected = !!useQuery(api.bridge).data?.browsers;
  const finish = () => { location.hash = "/dashboard"; saveSettings({ onboarded: true }); };

  const add = () => {
    const site = extra.trim();
    if (!site) return;
    if (!sites.includes(site)) setSites([...sites, site]);
    if (!chosen.includes(site)) setChosen([...chosen, site]);
    setExtra("");
  };
  const next = async () => {
    if (step === 1 && chosen.length && !(await attempt(api.importRules(chosen)))) return;
    if (step === 2) finish();
    else setStep(step + 1);
  };

  return (
    <main className="mx-auto flex min-h-screen w-full max-w-2xl flex-col justify-center gap-6 p-8">
      <p className="text-sm text-muted">Step {step + 1} of 3</p>
      {step === 0 && (
        <>
          <h1>Who’s keeping you company?</h1>
          <p className="text-muted">Your companion sits on your desktop while you work, and steps in when you drift.</p>
          <div className="grid grid-cols-2 gap-4">
            {CHARACTERS.map((c) => (
              <button key={c.id} type="button" aria-pressed={s.character === c.id} onClick={() => s.character !== c.id && saveSettings({ character: c.id, variant: "default" })}
                className={`flex flex-col items-center gap-1 rounded-2xl p-5 transition-colors duration-150 ${s.character === c.id ? "bg-accent-soft" : "bg-sunken hover:bg-rule"}`}>
                <Pet character={c.id} variant="default" animated={s.character === c.id} className="size-36" />
                <span className="text-lg font-medium">{c.name}</span>
                <span className="text-sm text-muted">{c.nature}</span>
              </button>
            ))}
          </div>
          <div>
            <label className="label" htmlFor="setup-name">Your name, if you’d like a greeting</label>
            <input id="setup-name" className="field" maxLength={40} autoComplete="given-name" defaultValue={s.name} onBlur={(e) => saveSettings({ name: e.target.value })} />
          </div>
        </>
      )}
      {step === 1 && (
        <>
          <h1>What pulls you away?</h1>
          <p className="text-muted">These close during a focus session and work as usual the rest of the time. You can add apps later in Settings.</p>
          <fieldset className="flex flex-wrap gap-2">
            <legend className="sr-only">Websites to block</legend>
            {sites.map((site) => (
              <label key={site} className="relative flex h-11 cursor-pointer items-center rounded-xl bg-sunken px-4 font-medium text-muted transition-colors duration-150 hover:bg-rule has-checked:bg-accent-soft has-checked:text-ink has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-(--color-focus)">
                <input type="checkbox" className="mr-2 size-4 accent-(--color-board) focus-visible:outline-none" checked={chosen.includes(site)}
                  onChange={(e) => setChosen(e.target.checked ? [...chosen, site] : chosen.filter((x) => x !== site))} />
                {site}
              </label>
            ))}
          </fieldset>
          <form className="flex max-w-sm gap-2" onSubmit={(e) => { e.preventDefault(); add(); }}>
            <input className="field" aria-label="Another website" placeholder="Another website" autoComplete="off" spellCheck={false} value={extra} onChange={(e) => setExtra(e.target.value)} />
            <button type="submit" className="btn btn-plain">Add</button>
          </form>
        </>
      )}
      {step === 2 && (
        <>
          <h1>{connected ? "Your browser is connected" : "Connect your browser"}</h1>
          <p className="text-muted" role="status">
            {connected ? "Websites on your list will close during focus sessions." : "Nudge can’t block websites until you do this. It takes about a minute, once per browser."}
          </p>
          {!connected && <ConnectSteps />}
        </>
      )}
      <div className="mt-2 flex items-center gap-2">
        <button type="button" className={`btn min-w-32 ${step === 2 && !connected ? "btn-plain" : "btn-primary"}`} onClick={next}>
          {step < 2 ? "Next" : connected ? "Start using Nudge" : "Do this later"}
        </button>
        {step > 0 && <button type="button" className="btn btn-quiet" onClick={() => setStep(step - 1)}>Back</button>}
        {step < 2 && <button type="button" className="btn btn-quiet ml-auto" onClick={finish}>Skip setup</button>}
      </div>
    </main>
  );
}
