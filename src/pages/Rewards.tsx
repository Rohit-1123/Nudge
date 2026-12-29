import { Check } from "lucide-react";
import { ACCESSORIES } from "../characters";
import { Pet } from "../characters/Pet";
import { Bar, Loaded, Page, Panel } from "../components/ui";
import { api } from "../lib/api";
import { plural, show } from "../lib/format";
import { useQuery, useSettings } from "../lib/store";

export default function Rewards() {
  const s = useSettings();
  const q = useQuery(api.rewards);
  return (
    <Page title="Rewards">
      <Loaded q={q} height={600}>
        {({ reward: r, achievements, streak, longest }) => {
          const next = ACCESSORIES.find((a) => a.level > r.level);
          return (
            <div className="grid gap-5">
              <Panel className="flex flex-wrap items-center gap-8">
                <Pet {...s} animated={s.animations} className="size-32 shrink-0" />
                <div className="min-w-60 flex-1">
                  <h2 className="!text-2xl">Level {r.level}</h2>
                  <p className="num mt-1 mb-3 text-muted">{r.to - r.xp} XP to level {r.level + 1}</p>
                  <Bar label="Progress to the next level" value={(r.xp - r.from) / (r.to - r.from)} />
                  <p className="mt-3 text-sm text-muted">A finished session earns 1 XP a minute. Reaching your daily goal adds 50.</p>
                </div>
                <dl className="grid gap-2">
                  <div className="flex justify-between gap-6"><dt className="text-muted">Streak</dt><dd className="num font-medium">{plural(streak, "day")}</dd></div>
                  <div className="flex justify-between gap-6"><dt className="text-muted">Longest</dt><dd className="num font-medium">{plural(longest, "day")}</dd></div>
                  <div className="flex justify-between gap-6"><dt className="text-muted">Next reward</dt><dd className="font-medium">{next ? `${next.name}, level ${next.level}` : "You have them all"}</dd></div>
                </dl>
              </Panel>
              <Panel title="Achievements">
                <ul className="grid grid-cols-3 gap-x-8 gap-y-6 max-[64rem]:grid-cols-2 max-sm:grid-cols-1">
                  {achievements.map((a) => (
                    <li key={a.id}>
                      <h3 className="flex items-center gap-2">{a.name}{a.unlockedAt && <Check size={16} aria-label="Unlocked" />}</h3>
                      <p className="mt-1 mb-3 text-sm text-muted">{a.how}</p>
                      {a.unlockedAt
                        ? <p className="text-sm">Unlocked {show(new Date(a.unlockedAt * 1000), { day: "numeric", month: "long" })}</p>
                        : <Bar label={`${a.name}: ${a.progress} of ${a.target}`} value={a.progress / a.target} />}
                    </li>
                  ))}
                </ul>
              </Panel>
              <p className="text-sm text-muted">Streaks forgive one day off in any seven.</p>
            </div>
          );
        }}
      </Loaded>
    </Page>
  );
}
