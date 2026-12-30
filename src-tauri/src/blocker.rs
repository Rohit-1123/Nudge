//! One distraction, start to finish: check, react, reach, close, record.
use crate::{focus::{self, App}, db, rules, settings::BlockMode, shell, win};
use serde::Serialize;
use serde_json::json;
use std::{thread::sleep, time::{Duration, Instant}};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};
use tokio::sync::mpsc::UnboundedSender;

pub enum Target {
    Tab { id: i64, index: u32, count: u32, reply: UnboundedSender<String> },
    App(win::Win),
}

type Act = Box<dyn FnOnce() + Send>;

#[derive(Default)]
pub struct Reaction {
    /// The close waiting for the paw to land.
    pub act: Option<Act>,
    pub paw: Option<Paw>,
    /// Which overlay is up, so an old safety timer never touches a newer one.
    pub turn: u64,
    /// What a snooze would let back in: the rule, and the tab if it was one.
    pub last: Option<(String, Option<TabRef>)>,
    /// Browsers already warned about in this session.
    pub unwatched: Vec<String>,
    /// Targets being handled, or warned about recently.
    pub seen: Vec<(String, Instant)>,
    /// The last tab counted. A page that asks "Leave site?" survives a close and must not count twice.
    pub counted: Option<(i64, String)>,
}

/// Overlay coordinates, in CSS pixels relative to the overlay window.
#[derive(Clone, Serialize)]
pub struct Paw {
    from: (f64, f64),
    to: (f64, f64),
    scale: f64,
    character: String,
    variant: String,
    intensity: f64,
}

/// A browser tab and the way to reach its extension.
type TabRef = (i64, UnboundedSender<String>);

const SNOOZE_SECS: i64 = 5 * 60;
const WARN_EVERY: Duration = Duration::from_secs(60);
const SAME_HIT: Duration = Duration::from_secs(4);

/// The rules in force, leaving out one that is snoozed.
pub fn rules_now(app: &AppHandle) -> Vec<rules::Rule> {
    let st = app.state::<App>();
    let resting = st.core.lock().unwrap().timer.snooze.pattern.clone();
    let mut all = db::rules(&st.db.lock().unwrap()).unwrap_or_default();
    all.retain(|r| r.allow || Some(&r.pattern) != resting.as_ref());
    all
}

fn snoozes_left(app: &AppHandle) -> bool {
    let st = app.state::<App>();
    let core = st.core.lock().unwrap();
    let s = &core.settings;
    core.timer.focusing() && s.block_mode == BlockMode::Normal && core.timer.snooze.used < s.snoozes
}

/// Whether the menu should offer a snooze, for when the companion's own button is out of reach.
pub fn can_snooze(app: &AppHandle) -> bool {
    snoozes_left(app) && app.state::<App>().reaction.lock().unwrap().last.is_some()
}

/// Lets the last blocked thing back in for five minutes.
pub fn snooze(app: &AppHandle) -> db::Res<()> {
    let st = app.state::<App>();
    if !snoozes_left(app) {
        return Err("No snoozes left in this session.".into());
    }
    let last = {
        let mut r = st.reaction.lock().unwrap();
        // Clicked before the paw landed: call it off.
        r.act = None;
        r.last.take()
    };
    let Some((pattern, tab)) = last else { return Err("There is nothing to snooze.".into()) };
    end(app);
    {
        let mut core = st.core.lock().unwrap();
        let used = core.timer.snooze.used + 1;
        core.timer.snooze = crate::timer::Snooze { used, pattern: Some(pattern), until: focus::now() + SNOOZE_SECS };
    }
    focus::changed(app);
    if let Some((id, reply)) = tab {
        let _ = reply.send(json!({ "type": "reopen", "tabId": id }).to_string());
    }
    shell::react(app, "happy", "Five minutes, then back to it", 4000);
    Ok(())
}

pub fn foreground_changed(app: &AppHandle, w: win::Win) {
    if !app.state::<App>().core.lock().unwrap().timer.focusing() || win::is_dialog(w) {
        return;
    }
    if let Some(exe) = win::exe_name(w) {
        if let Some(name) = rules::browser_name(&exe) {
            watch_browser(app, exe.clone(), name);
        }
        hit(app, &exe, Target::App(w));
    }
}

/// Says so, once a session, when websites can be opened in a browser Nudge can't see into.
// ponytail: goes by program, so a second profile without the extension is missed. Have it report its profile if that matters.
fn watch_browser(app: &AppHandle, exe: String, name: &'static str) {
    let st = app.state::<App>();
    let connected = move |app: &AppHandle| {
        let list = app.state::<App>().browsers.lock().unwrap().clone();
        list.iter().any(|b| *b == exe || b.is_empty())
    };
    if connected(app) || st.reaction.lock().unwrap().unwatched.iter().any(|b| b == name) {
        return;
    }
    st.reaction.lock().unwrap().unwatched.push(name.into());
    // A browser that just opened needs a moment to connect, and one that was open before Nudge looks once a minute.
    let wait = Duration::from_secs(10).max(Duration::from_secs(75).saturating_sub(st.opened.elapsed()));
    let app = app.clone();
    std::thread::spawn(move || {
        sleep(wait);
        let category = {
            let st = app.state::<App>();
            let core = st.core.lock().unwrap();
            core.timer.session.as_ref().filter(|_| core.timer.focusing()).map(|s| s.category.clone())
        };
        let Some(category) = category else { return };
        let all = rules_now(&app);
        let firefox = name == "Firefox";
        let blocked = firefox && rules::blocked_by(&all, "app", "firefox.exe", &category).is_some();
        if connected(&app) || blocked || !all.iter().any(|r| !r.allow && rules::applies(r, "site", &category)) {
            return;
        }
        let label = if firefox { "Block Firefox" } else { "Connect it" };
        shell::tell(&app, "tilt", &format!("I can’t see {name}"), 12_000, (label, "settings/blocking"));
    });
}

pub fn hit(app: &AppHandle, name: &str, target: Target) {
    let st = app.state::<App>();
    let (settings, category, snoozes) = {
        let core = st.core.lock().unwrap();
        // The extension’s word is not enough: the session and the rule are both checked here.
        match &core.timer.session {
            Some(s) if core.timer.focusing() => (core.settings.clone(), s.category.clone(), core.timer.snooze.used),
            _ => return,
        }
    };
    let kind = if matches!(target, Target::App(_)) { "app" } else { "site" };
    let all = rules_now(app);
    let Some(pattern) = rules::blocked_by(&all, kind, name, &category) else { return };

    let gentle = settings.block_mode == BlockMode::Gentle;
    let key = match &target {
        _ if gentle => pattern.clone(),
        Target::Tab { id, .. } => format!("tab {id}"),
        Target::App(w) => format!("app {w}"),
    };
    {
        let mut r = st.reaction.lock().unwrap();
        let ttl = if gentle { WARN_EVERY } else { SAME_HIT };
        r.seen.retain(|(_, at)| at.elapsed() < ttl);
        if r.seen.iter().any(|(k, _)| *k == key) {
            return;
        }
        r.seen.push((key, Instant::now()));
    }

    if gentle {
        shell::react(app, "annoyed", &format!("{pattern}? Really?"), 4000);
        record(app, kind, &pattern, false);
        return;
    }

    let point = aim(&target);
    let tab = match &target {
        Target::Tab { id, reply, .. } => Some((*id, reply.clone())),
        Target::App(_) => None,
    };
    st.reaction.lock().unwrap().last = Some((pattern.clone(), tab));
    if settings.block_mode == BlockMode::Normal && snoozes < settings.snoozes {
        shell::offer(app, "annoyed", &format!("{pattern} can wait"), 9000, Some(("Give me 5 minutes", "snooze")));
        shell::sync(app); // puts the same offer in the menu
    } else {
        shell::react(app, "annoyed", "", 1800);
    }
    let act: Act = {
        let (app, redirect) = (app.clone(), settings.redirect);
        Box::new(move || close(&app, target, kind, &pattern, redirect))
    };
    if settings.block_mode == BlockMode::Strict {
        act();
        reach(app, point, Box::new(|| {}));
    } else {
        reach(app, point, act);
    }
}

/// Where the paw should land, in physical pixels: the tab itself, or the window’s close button.
fn aim(target: &Target) -> Option<(f64, f64)> {
    match target {
        Target::App(w) => win::frame(*w).map(|r| (r.x + r.w - 24.0, r.y + 18.0)),
        Target::Tab { index, count, .. } => {
            let w = win::foreground();
            let browser = win::exe_name(w).is_some_and(|e| rules::BROWSERS.contains(&e.as_str()));
            let r = win::frame(w).filter(|_| browser)?;
            // ponytail: assumes a horizontal tab strip; vertical tabs still land on the right window.
            let strip = r.w - 200.0;
            let tab = (strip / (*count).max(1) as f64).min(240.0);
            Some((r.x + (40.0 + tab * (*index as f64 + 0.5)).clamp(20.0, r.w - 20.0), r.y + 22.0))
        }
    }
}

fn close(app: &AppHandle, target: Target, kind: &'static str, pattern: &str, redirect: bool) {
    match target {
        Target::Tab { id, reply, .. } => {
            let action = if redirect { "redirect" } else { "close" };
            let sent = reply.send(json!({ "type": "act", "tabId": id, "action": action }).to_string()).is_ok();
            let tab = Some((id, pattern.to_string()));
            let st = app.state::<App>();
            let repeat = std::mem::replace(&mut st.reaction.lock().unwrap().counted, tab.clone()) == tab;
            // Redirected tabs stay open, so coming back in one is a new distraction.
            if redirect || !repeat {
                record(app, kind, pattern, sent);
            }
        }
        Target::App(w) => {
            let (app, pattern) = (app.clone(), pattern.to_string());
            let asked = win::request_close(w);
            std::thread::spawn(move || {
                let until = Instant::now() + Duration::from_secs(4);
                while asked && win::is_open(w) && Instant::now() < until {
                    sleep(Duration::from_millis(200));
                }
                let closed = asked && !win::is_open(w);
                if !closed {
                    shell::react(&app, "annoyed", "It won’t close. Over to you.", 4000);
                }
                record(&app, kind, &pattern, closed);
            });
        }
    }
}

fn record(app: &AppHandle, kind: &str, pattern: &str, closed: bool) {
    let r = app.state::<App>().db.lock().unwrap().execute(
        "INSERT INTO distractions (kind, target, closed) VALUES (?, ?, ?)",
        rusqlite::params![kind, pattern, closed],
    );
    if let Err(e) = r {
        log!("could not record a distraction: {e}");
    }
    let _ = app.emit("changed", ());
}

/// Runs the close that is waiting on the paw. Safe to call twice.
pub fn land(app: &AppHandle) {
    let act = app.state::<App>().reaction.lock().unwrap().act.take();
    if let Some(act) = act {
        act();
    }
}

/// Plays the paw, then `act` when it lands. Every way the animation can fail still runs `act`.
pub fn reach(app: &AppHandle, point: Option<(f64, f64)>, act: Act) {
    let st = app.state::<App>();
    let s = st.core.lock().unwrap().settings.clone();
    let companion = app.get_webview_window("companion").filter(|w| w.is_visible().unwrap_or(false));
    let busy = app.get_webview_window("overlay").is_some();
    let plan = companion.filter(|_| s.animations && !busy).and_then(|c| {
        let (pos, size) = (c.outer_position().ok()?, c.outer_size().ok()?);
        let from = (pos.x as f64 + size.width as f64 * 0.5, pos.y as f64 + size.height as f64 * 0.72);
        let monitors = app.available_monitors().ok()?;
        let on = |p: (f64, f64)| {
            monitors.iter().find(|m| {
                let (o, z) = (m.position(), m.size());
                p.0 >= o.x as f64 && p.1 >= o.y as f64
                    && p.0 < (o.x + z.width as i32) as f64 && p.1 < (o.y + z.height as i32) as f64
            })
        };
        let (m, to) = match point.and_then(|p| on(p).map(|m| (m, p))) {
            Some(x) => x,
            None => {
                // No usable coordinates: swipe at the far edge of the companion’s own screen.
                let m = on(from).or(monitors.first())?;
                let (o, z) = (m.position(), m.size());
                let left = from.0 > o.x as f64 + z.width as f64 / 2.0;
                (m, (if left { o.x as f64 + 60.0 } else { (o.x + z.width as i32) as f64 - 60.0 }, o.y as f64 + z.height as f64 * 0.3))
            }
        };
        let (o, z, k) = (*m.position(), *m.size(), m.scale_factor());
        // From another screen the arm enters at the nearest edge.
        let css = |p: (f64, f64)| {
            ((p.0 - o.x as f64).clamp(0.0, z.width as f64) / k, (p.1 - o.y as f64).clamp(0.0, z.height as f64) / k)
        };
        let paw = Paw {
            from: css(from), to: css(to), scale: s.size, character: s.character.clone(), variant: s.variant.clone(),
            intensity: s.intensity,
        };
        Some((paw, o, z))
    });
    let Some((paw, origin, size)) = plan else {
        act();
        return;
    };

    let turn = {
        let mut r = st.reaction.lock().unwrap();
        r.act = Some(act);
        r.paw = Some(paw);
        r.turn += 1;
        r.turn
    };
    let made = WebviewWindowBuilder::new(app, "overlay", WebviewUrl::default())
        .title("Nudge paw")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .focused(false)
        .focusable(false)
        .visible(false)
        .build()
        .and_then(|w| {
            w.set_ignore_cursor_events(true)?;
            w.set_position(PhysicalPosition::new(origin.x, origin.y))?;
            // One pixel short, so Windows does not mistake it for a full-screen app.
            w.set_size(PhysicalSize::new(size.width, size.height - 1))?;
            w.show()
        });
    if made.is_err() {
        land(app);
        end(app);
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let current = || app.state::<App>().reaction.lock().unwrap().turn == turn;
        sleep(Duration::from_secs(4));
        if current() {
            land(&app);
        }
        sleep(Duration::from_secs(2));
        if current() {
            end(&app);
        }
    });
}

pub fn end(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("overlay") {
        let _ = w.destroy();
    }
}
