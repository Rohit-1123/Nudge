//! Windows, tray, menus and notifications.
use crate::{
    blocker, db,
    focus::{self, App},
    settings::Settings,
    timer::Kind,
};
use serde_json::json;
use std::{sync::atomic::{AtomicU64, Ordering}, time::{Duration, Instant}};
use tauri::{
    menu::{ContextMenu, Menu, MenuBuilder, MenuItemBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_notification::NotificationExt;

/// Room for the speech bubble, the character and the timer, before scaling.
const COMPANION: (f64, f64) = (200.0, 278.0);

fn settings(app: &AppHandle) -> Settings {
    app.state::<App>().core.lock().unwrap().settings.clone()
}

pub fn notify(app: &AppHandle, title: &str, body: &str) {
    if settings(app).notifications {
        if let Err(e) = app.notification().builder().title(title).body(body).show() {
            log!("notification failed: {e}");
        }
    }
}

pub fn react(app: &AppHandle, mood: &str, text: &str, ms: u32) {
    offer(app, mood, text, ms, None);
}

/// A reaction with a button in its speech bubble: a label, and `snooze`, `resume`, `stay`, `here` or the page to open.
pub fn offer(app: &AppHandle, mood: &str, text: &str, ms: u32, action: Option<(&str, &str)>) {
    if action.is_some() && settings(app).click_through {
        catch_clicks(app, ms);
    }
    let action = action.map(|(label, run)| json!({ "label": label, "run": run }));
    let _ = app.emit_to("companion", "react", json!({ "mood": mood, "text": text, "ms": ms, "action": action }));
}

/// An offer that must reach people who hide their companion too.
pub fn tell(app: &AppHandle, mood: &str, text: &str, ms: u32, action: (&str, &str)) {
    offer(app, mood, text, ms, Some(action));
    if !settings(app).show_companion {
        notify(app, "Nudge", text);
    }
}

/// Lets a click-through companion be clicked while its bubble holds a button.
fn catch_clicks(app: &AppHandle, ms: u32) {
    static TURN: AtomicU64 = AtomicU64::new(0);
    let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
    let Some(w) = app.get_webview_window("companion") else { return };
    let _ = w.set_ignore_cursor_events(false);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(ms as u64));
        // A newer button is still up; its own timer will finish.
        if TURN.load(Ordering::SeqCst) == turn {
            let _ = w.set_ignore_cursor_events(settings(&app).click_through);
        }
    });
}

pub fn open_main(app: &AppHandle, page: Option<&str>) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        if let Some(p) = page {
            let _ = app.emit_to("main", "open", p);
        }
    }
}

// ---- Companion -------------------------------------------------------------------------------

fn default_position(app: &AppHandle, w: &WebviewWindow) -> Option<PhysicalPosition<i32>> {
    let m = app.primary_monitor().ok()??;
    let (area, size) = (*m.work_area(), w.outer_size().ok()?);
    Some(PhysicalPosition::new(
        area.position.x + area.size.width as i32 - size.width as i32 - 24,
        area.position.y + area.size.height as i32 - size.height as i32,
    ))
}

/// Keeps the whole companion inside the working area of the screen its centre is on.
fn on_screen(app: &AppHandle, w: &WebviewWindow, p: PhysicalPosition<i32>) -> Option<PhysicalPosition<i32>> {
    let size = w.outer_size().ok()?;
    let (cx, cy) = (p.x + size.width as i32 / 2, p.y + size.height as i32 / 2);
    let monitors = app.available_monitors().ok()?;
    let m = monitors.iter().find(|m| {
        let (o, z) = (m.position(), m.size());
        cx >= o.x && cy >= o.y && cx < o.x + z.width as i32 && cy < o.y + z.height as i32
    })?;
    let a = m.work_area();
    let clamp = |v: i32, start: i32, len: u32, own: u32| v.clamp(start, (start + len as i32 - own as i32).max(start));
    Some(PhysicalPosition::new(
        clamp(p.x, a.position.x, a.size.width, size.width),
        clamp(p.y, a.position.y, a.size.height, size.height),
    ))
}

pub fn place_companion(app: &AppHandle, wanted: Option<PhysicalPosition<i32>>) {
    let Some(w) = app.get_webview_window("companion") else { return };
    // A saved spot on an unplugged monitor falls back to the default corner.
    let Some(p) = wanted.and_then(|p| on_screen(app, &w, p)).or_else(|| default_position(app, &w)) else { return };
    let _ = w.set_position(p);
    let _ = db::set(&app.state::<App>().db.lock().unwrap(), "position", &(p.x, p.y));
}

pub fn build_companion(app: &AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, "companion", WebviewUrl::default())
        .title("Nudge companion")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()?;
    apply_companion(app);
    let saved: Option<(i32, i32)> = db::get(&app.state::<App>().db.lock().unwrap(), "position");
    place_companion(app, saved.map(|(x, y)| PhysicalPosition::new(x, y)));
    Ok(())
}

pub fn apply_companion(app: &AppHandle) {
    let s = settings(app);
    if let Some(w) = app.get_webview_window("companion") {
        let _ = w.set_size(LogicalSize::new(COMPANION.0 * s.size, COMPANION.1 * s.size));
        let _ = w.set_always_on_top(s.always_on_top);
        let _ = w.set_ignore_cursor_events(s.click_through);
        if let Ok(p) = w.outer_position() {
            if let Some(q) = on_screen(app, &w, p).filter(|q| *q != p) {
                let _ = w.set_position(q);
            }
        }
    }
    sync(app);
}

// ---- Tray and menus --------------------------------------------------------------------------

fn menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let (s, session) = {
        let st = app.state::<App>();
        let core = st.core.lock().unwrap();
        (core.settings.clone(), core.timer.session.clone())
    };
    let item = |id: &str, text: &str| MenuItemBuilder::with_id(id, text).build(app);
    let mut m = MenuBuilder::new(app);
    m = match &session {
        Some(x) if x.running => m.item(&item("pause", "Pause timer")?).item(&item("stop", "Stop")?),
        Some(_) => m.item(&item("resume", "Resume timer")?).item(&item("stop", "Stop")?),
        None => m.item(&item("start", "Start focus session")?).item(&item("break", "Take a short break")?),
    };
    if session.is_some() {
        m = m.item(&item("extend", "Add 5 minutes")?);
    }
    if blocker::can_snooze(app) {
        m = m.item(&item("snooze", "Give me 5 minutes")?);
    }
    m = m
        .separator()
        .item(&item("open", "Open dashboard")?)
        .item(&if s.show_companion { item("hide", "Hide companion")? } else { item("show", "Show companion")? })
        .item(&item("swap", if s.character == "cat" { "Switch to dog" } else { "Switch to cat" })?)
        .item(&item("through", if s.click_through { "Let me click the companion" } else { "Click through the companion" })?);
    m.separator().item(&item("quit", "Quit Nudge")?).build()
}

pub fn popup(app: &AppHandle, w: &tauri::Window) -> tauri::Result<()> {
    menu(app)?.popup(w.clone())
}

pub fn on_menu(app: &AppHandle, id: &str) {
    let edit = |f: fn(&mut Settings)| {
        let mut s = settings(app);
        f(&mut s);
        if let Err(e) = save_settings(app, s) {
            log!("{e}");
        }
    };
    match id {
        "start" => {
            let last = app.state::<App>().core.lock().unwrap().timer.last_focus.clone();
            let kind = last.as_ref().map_or(Kind::Pomodoro, |l| l.kind);
            let _ = focus::start(app, kind, None, last.and_then(|l| l.task_id), None);
        }
        "break" => {
            let _ = focus::start(app, Kind::ShortBreak, None, None, None);
        }
        "pause" => {
            let _ = focus::ask_pause(app);
        }
        "extend" => focus::extend(app),
        "resume" => focus::set_running(app, true),
        "stop" => {
            let _ = focus::ask_stop(app);
        }
        "snooze" => {
            let _ = blocker::snooze(app);
        }
        "open" => open_main(app, None),
        "show" => edit(|s| s.show_companion = true),
        "hide" => edit(|s| s.show_companion = false),
        "swap" => edit(|s| {
            s.character = if s.character == "cat" { "dog" } else { "cat" }.into();
            s.variant = "default".into();
        }),
        "through" => edit(|s| s.click_through = !s.click_through),
        "quit" => {
            let _ = focus::ask_quit(app);
        }
        _ => {}
    }
}

pub fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let mut tray = TrayIconBuilder::with_id("tray")
        .menu(&menu(app)?)
        .show_menu_on_left_click(false)
        .tooltip("Nudge")
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                open_main(tray.app_handle(), None);
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

pub fn tooltip(app: &AppHandle) {
    let left = app.state::<App>().core.lock().unwrap().timer.session.as_ref().map(|s| {
        let min = (s.planned_ms - s.elapsed_ms.min(s.planned_ms)).div_ceil(60_000);
        if s.running { format!("Nudge: {min} min left") } else { format!("Nudge: paused, {min} min left") }
    });
    if let Some(t) = app.tray_by_id("tray") {
        let _ = t.set_tooltip(Some(left.unwrap_or_else(|| "Nudge".into())));
    }
}

/// Brings the tray and the companion's visibility in line with the current state.
pub fn sync(app: &AppHandle) {
    tooltip(app);
    if let (Some(t), Ok(m)) = (app.tray_by_id("tray"), menu(app)) {
        let _ = t.set_menu(Some(m));
    }
    if let Some(w) = app.get_webview_window("companion") {
        let show = {
            let st = app.state::<App>();
            let core = st.core.lock().unwrap();
            let wanted = core.timer.session.is_some() || Instant::now() < core.linger;
            core.settings.show_companion && (!core.settings.only_during_focus || wanted)
        };
        if show != w.is_visible().unwrap_or(false) {
            let _ = if show { w.show() } else { w.hide() };
        }
    }
}

pub fn save_settings(app: &AppHandle, s: Settings) -> db::Res<()> {
    let s = s.clamped();
    let st = app.state::<App>();
    let old = settings(app);
    if s.launch_at_startup != old.launch_at_startup {
        let auto = app.autolaunch();
        if s.launch_at_startup { auto.enable() } else { auto.disable() }
            .map_err(|e| format!("Windows refused the startup change: {e}"))?;
    }
    db::set(&st.db.lock().unwrap(), "app", &s)?;
    st.core.lock().unwrap().settings = s.clone();
    let _ = app.emit("settings", &s);
    let _ = st.bridge.send(false);
    apply_companion(app);
    Ok(())
}
