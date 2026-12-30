//! Shared state and the session lifecycle. Every change goes through `changed`, which persists and announces it.
use crate::{
    blocker::{self, Reaction},
    db::{self, Res},
    rewards,
    settings::{BlockMode, Settings},
    shell,
    timer::{Kind, Session, Tick, Timer},
    win,
};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::{
    sync::{Condvar, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::broadcast;

pub struct Core {
    pub timer: Timer,
    pub settings: Settings,
    last_tick: Instant,
    /// Keeps a companion that only shows during focus around long enough to celebrate.
    pub linger: Instant,
    /// This pause has had its reminder.
    reminded: bool,
    /// When "Still there?" was asked, while nobody has answered.
    asked: Option<Instant>,
    /// The timer paused itself because nobody answered.
    left: bool,
}

/// Lock order: `core`, then `db`. Never hold either while calling into a window.
pub struct App {
    pub core: Mutex<Core>,
    pub db: Mutex<Connection>,
    wake: Condvar,
    pub reaction: Mutex<Reaction>,
    /// `false`: the session or rules changed. `true`: the pairing token changed.
    pub bridge: broadcast::Sender<bool>,
    /// The program behind each connected extension, or "" if Windows wouldn't say.
    pub browsers: Mutex<Vec<String>>,
    /// Counts the waits Strict mode asks for, and whether one is under way.
    waiting: Mutex<(u64, bool)>,
    pub opened: Instant,
    pub bridge_error: Mutex<Option<String>>,
    pub update: Mutex<Option<crate::update::Ready>>,
}

impl App {
    pub fn new(db: Connection) -> Res<Self> {
        if db::get::<String>(&db, "token").is_none() {
            db::new_token(&db)?;
        }
        // People who used Nudge before setup existed don't need it.
        if let Some(mut saved) = db::get::<Value>(&db, "app") {
            if saved.get("onboarded").is_none() {
                saved["onboarded"] = json!(true);
                db::set(&db, "app", &saved)?;
            }
        }
        let mut timer: Timer = db::get(&db, "timer").unwrap_or_default();
        if let Some(s) = timer.session.as_mut().filter(|s| s.running) {
            s.running = false;
            timer.recovered = true;
        }
        Ok(Self {
            core: Mutex::new(Core { timer, settings: db::settings(&db), last_tick: Instant::now(), linger: Instant::now(), reminded: false, asked: None, left: false }),
            db: Mutex::new(db),
            wake: Condvar::new(),
            reaction: Mutex::default(),
            bridge: broadcast::channel(16).0,
            browsers: Mutex::default(),
            waiting: Mutex::default(),
            opened: Instant::now(),
            bridge_error: Mutex::default(),
            update: Mutex::default(),
        })
    }
}

pub fn now() -> i64 {
    std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs() as i64)
}

pub fn snapshot(app: &AppHandle) -> Value {
    json!(app.state::<App>().core.lock().unwrap().timer)
}

fn persist(app: &AppHandle) {
    let st = app.state::<App>();
    let t = st.core.lock().unwrap().timer.clone();
    if let Err(e) = db::set(&st.db.lock().unwrap(), "timer", &t) {
        log!("could not save the timer: {e}");
    };
}

pub fn changed(app: &AppHandle) {
    persist(app);
    let st = app.state::<App>();
    st.wake.notify_all();
    let _ = st.bridge.send(false);
    let _ = app.emit("timer", snapshot(app));
    shell::sync(app);
    // Something distracting may already be open.
    blocker::foreground_changed(app, win::foreground());
}

/// Debug builds can turn these minutes into seconds, so a test needn't wait for them.
fn minutes(n: u64) -> Duration {
    let fast = cfg!(debug_assertions) && std::env::var_os("NUDGE_FAST").is_some();
    Duration::from_secs(if fast { n } else { n * 60 })
}
const QUIET_MIN: u64 = 10;

#[derive(Debug, PartialEq)]
enum Away {
    Here,
    Ask,
    Waiting,
    Left,
}
/// After ten quiet minutes, ask; after one more without an answer, they have left.
fn away(idle: Duration, asked: Option<Duration>) -> Away {
    match asked {
        _ if idle < minutes(QUIET_MIN) => Away::Here,
        None => Away::Ask,
        Some(ago) if ago >= minutes(1) => Away::Left,
        Some(_) => Away::Waiting,
    }
}

/// Waits for a session to run. A paused focus session gets one reminder, once someone is there to see it.
fn until_running<'a>(app: &AppHandle, st: &'a App) -> MutexGuard<'a, Core> {
    let mut core = st.core.lock().unwrap();
    while !core.timer.running() {
        let paused = core.timer.session.as_ref().is_some_and(|s| s.kind.is_focus());
        if !paused || core.reminded {
            core = st.wake.wait(core).unwrap();
            continue;
        }
        let left = if core.left { Duration::ZERO } else { minutes(QUIET_MIN).saturating_sub(core.last_tick.elapsed()) };
        if !left.is_zero() {
            core = st.wake.wait_timeout(core, left).unwrap().0;
        } else if win::idle() > Duration::from_secs(5) {
            core = st.wake.wait_timeout(core, Duration::from_secs(3)).unwrap().0;
        } else {
            core.reminded = true;
            let text = if core.left { "You were away, so I paused" } else { "Still paused. Carry on?" };
            drop(core);
            shell::tell(app, "tilt", text, 20_000, ("Resume", "resume"));
            core = st.core.lock().unwrap();
        }
    }
    (core.reminded, core.left) = (false, false);
    core
}

/// One thread. It sleeps on the condvar whenever nothing is running.
pub fn run_clock(app: AppHandle) {
    std::thread::spawn(move || {
        let st = app.state::<App>();
        let mut beats = 0u32;
        loop {
            let (tick, woke, quiet) = {
                let core = until_running(&app, &st);
                let (mut core, _) = st.wake.wait_timeout(core, Duration::from_secs(1)).unwrap();
                let delta = core.last_tick.elapsed();
                core.last_tick = Instant::now();
                let tick = core.timer.tick(delta.as_millis() as u64);
                let mut quiet = Away::Here;
                if tick == Tick::Running && core.settings.away_check && core.timer.focusing() {
                    let idle = win::idle();
                    quiet = away(idle, core.asked.map(|at| at.elapsed()));
                    match quiet {
                        Away::Ask => core.asked = Some(Instant::now()),
                        Away::Waiting => {}
                        Away::Here | Away::Left => core.asked = None,
                    }
                    if let (Away::Left, Some(s)) = (&quiet, core.timer.session.as_mut()) {
                        // Time nobody was there for isn't focus.
                        s.elapsed_ms = s.elapsed_ms.saturating_sub(idle.as_millis() as u64);
                        s.running = false;
                        core.left = true;
                    }
                }
                (tick, core.timer.wake(now()), quiet)
            };
            match quiet {
                Away::Here | Away::Waiting => {}
                Away::Ask => shell::tell(&app, "tilt", "Still there?", minutes(1).as_millis() as u32, ("I’m here", "here")),
                Away::Left => {
                    changed(&app);
                    continue;
                }
            }
            if woke && tick == Tick::Running {
                shell::react(&app, "tilt", "Time’s up", 3000);
                changed(&app);
            }
            match tick {
                Tick::Running => {
                    let _ = app.emit("timer", snapshot(&app));
                    beats += 1;
                    if beats.is_multiple_of(15) {
                        persist(&app);
                        shell::tooltip(&app);
                    }
                }
                Tick::Slept => {
                    changed(&app);
                    shell::offer(&app, "tilt", "Paused while your PC slept", 20_000, Some(("Resume", "resume")));
                    shell::notify(&app, "Timer paused", "Your PC went to sleep. Resume when you’re ready.");
                }
                Tick::Finished => finish(&app),
            }
        }
    });
}

pub fn start(app: &AppHandle, kind: Kind, category: Option<String>, task_id: Option<i64>, minutes: Option<u32>) -> Res<()> {
    stop(app)?;
    let st = app.state::<App>();
    let today: String =
        st.db.lock().unwrap().query_row("SELECT date('now', 'localtime')", [], |r| r.get(0)).map_err(db::err)?;
    {
        let mut core = st.core.lock().unwrap();
        core.timer.new_day(&today);
        let last = core.timer.last_focus.clone();
        let mins = minutes.unwrap_or(kind.minutes(&core.settings)).clamp(1, 480);
        let category = category
            .filter(|c| !c.trim().is_empty())
            .or(last.as_ref().map(|l| l.category.clone()))
            .unwrap_or_else(|| core.settings.default_category.clone());
        core.timer.session = Some(Session {
            kind,
            category,
            task_id,
            started_at: now(),
            planned_ms: mins as u64 * 60_000,
            elapsed_ms: 0,
            running: true,
        });
        core.timer.recovered = false;
        core.timer.next = None;
        core.timer.snooze = Default::default();
        core.last_tick = Instant::now();
    }
    // What was blocked last session can't be snoozed in this one.
    {
        let mut r = st.reaction.lock().unwrap();
        r.last = None;
        r.unwatched.clear();
    }
    changed(app);
    if kind.is_focus() && crate::bridge::blind(app) {
        shell::react(app, "tilt", "Connect your browser so I can block sites", 7000);
    }
    if !kind.is_focus() {
        shell::notify(app, "Break started", "Step away for a bit. I’ll call you back.");
    }
    Ok(())
}

const WAIT: Duration = Duration::from_secs(10);

/// Runs something that would end or weaken blocking. In a strict session it waits first, so an impulse can pass.
pub fn loosen(app: &AppHandle, what: &str, act: impl FnOnce(&AppHandle) -> Res<()> + Send + 'static) -> Res<()> {
    let st = app.state::<App>();
    let strict = {
        let core = st.core.lock().unwrap();
        core.timer.focusing() && core.settings.block_mode == BlockMode::Strict
    };
    if !strict {
        return act(app);
    }
    let turn = {
        let mut w = st.waiting.lock().unwrap();
        if w.1 {
            return Err("Something is already waiting. Try again in a few seconds.".into());
        }
        *w = (w.0 + 1, true);
        w.0
    };
    let _ = app.emit("wait", json!({ "what": what, "ms": WAIT.as_millis() as u64 }));
    shell::tell(app, "tilt", &format!("{what} in 10 seconds"), WAIT.as_millis() as u32, ("Keep going", "stay"));
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(WAIT);
        {
            let st = app.state::<App>();
            let mut w = st.waiting.lock().unwrap();
            if *w != (turn, true) {
                return;
            }
            w.1 = false;
        }
        let _ = app.emit("wait", ());
        if let Err(e) = act(&app) {
            log!("{e}");
            shell::notify(&app, "That didn’t work", &e);
        }
    });
    Ok(())
}

/// They thought better of it.
pub fn stay(app: &AppHandle) {
    app.state::<App>().waiting.lock().unwrap().1 = false;
    let _ = app.emit("wait", ());
}

/// `loosen` for the session itself. If that session ends while waiting, the next one is left alone.
fn loosen_session(app: &AppHandle, what: &str, act: fn(&AppHandle) -> Res<()>) -> Res<()> {
    let which = |app: &AppHandle| app.state::<App>().core.lock().unwrap().timer.session.as_ref().map(|s| s.started_at);
    let asked = which(app);
    loosen(app, what, move |app| if which(app) == asked { act(app) } else { Ok(()) })
}
pub fn ask_pause(app: &AppHandle) -> Res<()> {
    loosen_session(app, "Pausing", |app| {
        set_running(app, false);
        Ok(())
    })
}
pub fn ask_stop(app: &AppHandle) -> Res<()> {
    loosen_session(app, "Stopping", stop)
}
pub fn ask_quit(app: &AppHandle) -> Res<()> {
    loosen(app, "Quitting", |app| {
        app.exit(0);
        Ok(())
    })
}

pub fn extend(app: &AppHandle) {
    app.state::<App>().core.lock().unwrap().timer.extend(5 * 60_000);
    changed(app);
}

pub fn set_running(app: &AppHandle, running: bool) {
    {
        let st = app.state::<App>();
        let mut core = st.core.lock().unwrap();
        core.last_tick = Instant::now();
        core.timer.recovered = false;
        match core.timer.session.as_mut() {
            Some(s) => s.running = running,
            None => return,
        }
    }
    changed(app);
}

/// Ends early. Anything over a minute still counts as focus time.
pub fn stop(app: &AppHandle) -> Res<()> {
    let st = app.state::<App>();
    let (done, goal) = {
        let mut core = st.core.lock().unwrap();
        core.timer.recovered = false;
        core.timer.next = None;
        (core.timer.session.take(), core.settings.daily_goal_min)
    };
    let Some(done) = done else { return Ok(()) };
    let mut result = Ok(());
    if done.kind.is_focus() && done.elapsed_ms >= 60_000 {
        result = settle(app, &done, false, goal).map(|_| ());
    }
    changed(app);
    let _ = app.emit("changed", ());
    result
}

fn settle(app: &AppHandle, s: &Session, completed: bool, goal: u32) -> Res<rewards::Earned> {
    let st = app.state::<App>();
    let earned = {
        let mut c = st.db.lock().unwrap();
        let tx = c.transaction().map_err(db::err)?;
        db::record_session(&tx, s, completed)?;
        let earned = rewards::award(&tx, s, completed, goal)?;
        tx.commit().map_err(db::err)?;
        earned
    };
    if earned.goal {
        shell::notify(app, "Daily goal reached", "That’s the day’s focus done. Anything more is a bonus.");
    }
    for name in &earned.achievements {
        shell::notify(app, "Achievement unlocked", name);
    }
    Ok(earned)
}

/// As long as the longest reaction to a finished session.
const LINGER: Duration = Duration::from_secs(6);

fn finish(app: &AppHandle) {
    let st = app.state::<App>();
    let (done, next, s) = {
        let mut core = st.core.lock().unwrap();
        let s = core.settings.clone();
        match core.timer.finish(&s) {
            Some((d, n)) => (d, n, s),
            None => return,
        }
    };
    let focus = done.kind.is_focus();
    // The companion announces the end itself when it can be heard.
    if s.sounds && !(s.voice && s.show_companion) {
        win::chime();
    }
    if focus {
        match settle(app, &done, true, s.daily_goal_min) {
            Ok(e) => {
                let text = match (e.level_up, e.achievements.first()) {
                    (Some(l), _) => format!("Level {l}!"),
                    (_, Some(a)) => format!("{a}!"),
                    _ if e.goal => "Daily goal reached!".into(),
                    _ => format!("Done! +{} XP", e.xp),
                };
                shell::react(app, "celebrate", &text, 6000);
            }
            Err(e) => {
                log!("could not save the session: {e}");
                shell::notify(app, "Session not saved", &e);
            }
        }
        shell::notify(app, "Session complete", &format!("{} minutes of {}.", done.planned_ms / 60_000, done.category));
    } else {
        shell::react(app, "happy", "Ready when you are", 5000);
        shell::notify(app, "Break over", "Ready for the next one?");
    }
    let auto = if focus { s.auto_break } else { s.auto_next };
    if auto {
        let task = if focus { None } else { st.core.lock().unwrap().timer.last_focus.as_ref().and_then(|l| l.task_id) };
        let _ = start(app, next, None, task, None);
    } else {
        st.core.lock().unwrap().linger = Instant::now() + LINGER;
        changed(app);
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(LINGER);
            shell::sync(&app);
        });
    }
    let _ = app.emit("changed", ());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_once_then_leaves_a_minute_later() {
        let m = |n: u64| Duration::from_secs(n * 60);
        assert_eq!(away(m(9), None), Away::Here);
        assert_eq!(away(m(10), None), Away::Ask);
        assert_eq!(away(m(10), Some(m(0))), Away::Waiting);
        assert_eq!(away(m(11), Some(m(1))), Away::Left);
        assert_eq!(away(m(0), Some(m(1))), Away::Here);
        // Gone since before the session began: they still get their minute.
        assert_eq!(away(m(40), None), Away::Ask);
        assert_eq!(away(m(40), Some(m(0))), Away::Waiting);
    }
}
