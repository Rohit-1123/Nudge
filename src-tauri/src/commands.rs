use crate::{
    blocker::{self, Paw},
    bridge,
    db::{self, err, Res},
    focus::{self, App},
    rewards, rules,
    settings::{BlockMode, Settings},
    shell,
    timer::Kind,
    update, win,
};
use rusqlite::params;
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

type S<'a> = State<'a, App>;

fn touched(app: &AppHandle) {
    let _ = app.emit("changed", ());
}

#[tauri::command]
pub fn boot(app: AppHandle, st: S) -> Value {
    let s = st.core.lock().unwrap().settings.clone();
    json!({
        "timer": focus::snapshot(&app), "settings": s,
        "version": app.package_info().version.to_string(), "update": update::ready(&app),
    })
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Res<Option<String>> {
    update::check(&app).await
}
#[tauri::command(async)]
pub fn update_install(app: AppHandle) -> Res<()> {
    focus::loosen(&app, "Restarting", update::install)
}

#[tauri::command]
pub fn bridge_info(app: AppHandle, st: S) -> Value {
    json!({
        "token": db::get::<String>(&st.db.lock().unwrap(), "token"),
        "browsers": st.browsers.lock().unwrap().len(),
        "error": *st.bridge_error.lock().unwrap(),
        "blind": bridge::blind(&app),
        "folder": extension_dir(&app).ok(),
        "port": bridge::port(),
    })
}

#[tauri::command]
pub fn bridge_new_token(app: AppHandle, st: S) -> Res<()> {
    db::new_token(&st.db.lock().unwrap())?;
    bridge::share_token(&app);
    let _ = st.bridge.send(true);
    Ok(())
}

/// The extension ships inside the app; browsers load it from this folder.
fn extension_dir(app: &AppHandle) -> Res<String> {
    let bundled = app.path().resource_dir().map_err(err)?.join("extension");
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extension");
    let dir = if cfg!(debug_assertions) { source.canonicalize().map_err(err)? } else { bundled };
    // Folder pickers do not understand the \\?\ prefix.
    Ok(dir.to_string_lossy().trim_start_matches(r"\\?\").to_string())
}

// ---- Timer ---------------------------------------------------------------------------------

#[tauri::command(async)]
pub fn start(app: AppHandle, kind: Kind, category: Option<String>, task_id: Option<i64>, minutes: Option<u32>) -> Res<()> {
    // Starting one session ends another.
    focus::loosen(&app, "Switching", move |app| focus::start(app, kind, category, task_id, minutes))
}
#[tauri::command(async)]
pub fn set_running(app: AppHandle, running: bool) -> Res<()> {
    if !running {
        return focus::ask_pause(&app);
    }
    focus::set_running(&app, true);
    Ok(())
}
#[tauri::command(async)]
pub fn extend(app: AppHandle) {
    focus::extend(&app)
}
#[tauri::command(async)]
pub fn stay(app: AppHandle) {
    focus::stay(&app)
}
#[tauri::command(async)]
pub fn stop(app: AppHandle) -> Res<()> {
    focus::ask_stop(&app)
}

// ---- Tasks and categories ------------------------------------------------------------------

#[derive(Deserialize)]
pub struct Task {
    id: Option<i64>,
    title: String,
    description: String,
    category: String,
    priority: i64,
    estimate_min: Option<i64>,
}

#[tauri::command]
pub fn tasks(st: S) -> Res<Vec<Value>> {
    db::rows(
        &st.db.lock().unwrap(),
        "SELECT t.*, coalesce(sum(s.focus_secs), 0) spent_secs FROM tasks t LEFT JOIN sessions s ON s.task_id = t.id
         GROUP BY t.id ORDER BY t.done_at IS NOT NULL, t.done_at DESC, t.priority DESC, t.id DESC LIMIT 500",
        [],
    )
}

#[tauri::command]
pub fn task_save(app: AppHandle, st: S, task: Task) -> Res<i64> {
    let title = task.title.trim();
    if title.is_empty() || title.chars().count() > 200 {
        return Err("Give the task a title of up to 200 characters.".into());
    }
    let id = {
        let c = st.db.lock().unwrap();
        let p = params![title, task.description.trim(), task.category, task.priority, task.estimate_min, task.id];
        c.query_row(
            if task.id.is_some() {
                "UPDATE tasks SET title = ?1, description = ?2, category = ?3, priority = ?4, estimate_min = ?5
                 WHERE id = ?6 RETURNING id"
            } else {
                "INSERT INTO tasks (title, description, category, priority, estimate_min, id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6) RETURNING id"
            },
            p,
            |r| r.get(0),
        )
        .map_err(err)?
    };
    touched(&app);
    Ok(id)
}

#[tauri::command]
pub fn task_done(app: AppHandle, st: S, id: i64, done: bool) -> Res<()> {
    st.db
        .lock()
        .unwrap()
        .execute("UPDATE tasks SET done_at = CASE WHEN ?2 THEN unixepoch() END WHERE id = ?1", params![id, done])
        .map_err(err)?;
    if done {
        shell::react(&app, "happy", "Nice, one down", 3000);
    }
    touched(&app);
    Ok(())
}

#[tauri::command]
pub fn task_delete(app: AppHandle, st: S, id: i64) -> Res<()> {
    st.db.lock().unwrap().execute("DELETE FROM tasks WHERE id = ?", [id]).map_err(err)?;
    touched(&app);
    Ok(())
}

#[tauri::command]
pub fn categories(st: S) -> Res<Vec<Value>> {
    db::rows(&st.db.lock().unwrap(), "SELECT * FROM categories ORDER BY id", [])
}

#[tauri::command]
pub fn category_add(app: AppHandle, st: S, name: String) -> Res<()> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return Err("Use 1 to 40 characters.".into());
    }
    let n = st.db.lock().unwrap().execute("INSERT OR IGNORE INTO categories (name) VALUES (?)", [name]).map_err(err)?;
    if n == 0 {
        return Err("That category already exists.".into());
    }
    touched(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn category_delete(app: AppHandle, name: String) -> Res<()> {
    focus::loosen(&app, "Removing the category", move |app| {
        let st = app.state::<App>();
        {
            let c = st.db.lock().unwrap();
            if c.execute("DELETE FROM categories WHERE name = ? AND NOT builtin", [&name]).map_err(err)? == 0 {
                return Ok(());
            }
            c.execute("DELETE FROM rules WHERE category = ?", [&name]).map_err(err)?;
        }
        // Nothing new should be filed under it.
        let mut s = st.core.lock().unwrap().settings.clone();
        if s.default_category == name {
            s.default_category = Settings::default().default_category;
            shell::save_settings(app, s.clone())?;
        }
        if let Some(l) = st.core.lock().unwrap().timer.last_focus.as_mut().filter(|l| l.category == name) {
            l.category = s.default_category;
        }
        focus::changed(app);
        rules_changed(app);
        Ok(())
    })
}

// ---- Blocking rules ------------------------------------------------------------------------

fn rules_changed(app: &AppHandle) {
    let _ = app.state::<App>().bridge.send(false);
    touched(app);
}

#[tauri::command]
pub fn rules_list(st: S) -> Res<Vec<rules::Rule>> {
    db::rules(&st.db.lock().unwrap())
}

#[tauri::command(async)]
pub fn rule_add(app: AppHandle, kind: String, input: String, allow: bool, category: Option<String>) -> Res<()> {
    let pattern = if kind == "app" { rules::normalize_app(&input)? } else { rules::normalize_site(&input)? };
    let add = move |app: &AppHandle| {
        if !db::add_rule(&app.state::<App>().db.lock().unwrap(), &kind, &pattern, allow, category.as_deref())? {
            return Err(format!("{pattern} is already on the list."));
        }
        rules_changed(app);
        Ok(())
    };
    if allow { focus::loosen(&app, "Allowing it", add) } else { add(&app) }
}

/// Changes a rule, waiting first if that would let more through: a block going off, or an exception coming on.
fn edit_rule(app: &AppHandle, id: i64, on: bool, what: &str, sql: &'static str) -> Res<()> {
    let rule = db::rules(&app.state::<App>().db.lock().unwrap())?.into_iter().find(|r| r.id == id);
    let edit = move |app: &AppHandle| {
        app.state::<App>().db.lock().unwrap().execute(sql, [id]).map_err(err)?;
        rules_changed(app);
        Ok(())
    };
    match rule {
        Some(r) if r.enabled != on && r.allow == on => focus::loosen(app, what, edit),
        _ => edit(app),
    }
}

#[tauri::command(async)]
pub fn rule_toggle(app: AppHandle, id: i64, enabled: bool) -> Res<()> {
    if enabled {
        edit_rule(&app, id, true, "Allowing it", "UPDATE rules SET enabled = 1 WHERE id = ?")
    } else {
        edit_rule(&app, id, false, "Switching it off", "UPDATE rules SET enabled = 0 WHERE id = ?")
    }
}

#[tauri::command(async)]
pub fn rule_delete(app: AppHandle, id: i64) -> Res<()> {
    edit_rule(&app, id, false, "Removing it", "DELETE FROM rules WHERE id = ?")
}

#[tauri::command]
pub fn rules_import(app: AppHandle, st: S, sites: Vec<String>) -> Res<()> {
    {
        let sites = sites.iter().map(|s| rules::normalize_site(s)).collect::<Res<Vec<_>>>()?;
        let c = st.db.lock().unwrap();
        for site in sites {
            db::add_rule(&c, "site", &site, false, None)?;
        }
    }
    rules_changed(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn pick_program(app: AppHandle) -> Option<String> {
    let f = app.dialog().file().add_filter("Programs", &["exe"]).blocking_pick_file()?;
    Some(f.into_path().ok()?.file_name()?.to_string_lossy().into_owned())
}

// ---- Reports and data ----------------------------------------------------------------------

#[tauri::command]
pub fn dashboard(st: S) -> Res<Value> {
    db::dashboard(&st.db.lock().unwrap())
}
#[tauri::command]
pub fn analytics(st: S, from: String, to: String) -> Res<Value> {
    db::analytics(&st.db.lock().unwrap(), &from, &to)
}
#[tauri::command]
pub fn recap(st: S, back: u32) -> Res<Value> {
    db::recap(&st.db.lock().unwrap(), back)
}
#[tauri::command(async)]
pub fn snooze(app: AppHandle) -> Res<()> {
    blocker::snooze(&app)
}
#[tauri::command]
pub fn rewards_overview(st: S) -> Res<Value> {
    rewards::overview(&st.db.lock().unwrap())
}

#[tauri::command(async)]
pub fn export_data(app: AppHandle, st: S) -> Res<Option<String>> {
    let Some(f) = app.dialog().file().set_file_name("nudge-export.json").add_filter("JSON", &["json"]).blocking_save_file()
    else {
        return Ok(None);
    };
    let path = f.into_path().map_err(err)?;
    let out = db::dump(&st.db.lock().unwrap())?;
    std::fs::write(&path, serde_json::to_string_pretty(&out).map_err(err)?).map_err(err)?;
    Ok(Some(path.display().to_string()))
}

/// Swaps everything for an export. What was here is exported first; the answer is where to.
#[tauri::command(async)]
pub fn restore_data(app: AppHandle) -> Res<Option<String>> {
    let Some(f) = app.dialog().file().add_filter("JSON", &["json"]).blocking_pick_file() else { return Ok(None) };
    restore_from(&app, &f.into_path().map_err(err)?).map(Some)
}

pub fn restore_from(app: &AppHandle, path: &std::path::Path) -> Res<String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("Couldn’t read that file: {e}"))?;
    let data: Value = serde_json::from_str(&text).map_err(|_| "That file isn’t a Nudge export.")?;
    let backup = app.path().app_data_dir().map_err(err)?.join("nudge-before-restore.json");
    let st = app.state::<App>();
    let old = {
        // Held throughout, so no session can start halfway.
        let mut core = st.core.lock().unwrap();
        if core.timer.session.is_some() {
            return Err("Finish or stop your session first.".into());
        }
        let mut c = st.db.lock().unwrap();
        let before = serde_json::to_string_pretty(&db::dump(&c)?).map_err(err)?;
        std::fs::write(&backup, before).map_err(|e| format!("Couldn’t save a copy of what’s here first: {e}"))?;
        db::restore(&mut c, &data)?;
        // It may point at tasks that are gone.
        core.timer = Default::default();
        core.settings.clone()
    };
    // Older exports have no settings.
    if let Some(s) = data.get("settings").and_then(|s| serde_json::from_value::<Settings>(s.clone()).ok()) {
        shell::save_settings(app, Settings { launch_at_startup: old.launch_at_startup, onboarded: true, ..s })?;
    }
    focus::changed(app);
    rules_changed(app);
    Ok(backup.display().to_string())
}

/// `history` clears sessions and distractions. `statistics` also resets XP and achievements.
#[tauri::command]
pub fn clear_data(app: AppHandle, st: S, what: String) -> Res<()> {
    let sql = match what.as_str() {
        "history" => "BEGIN; DELETE FROM sessions; DELETE FROM distractions; COMMIT;",
        "statistics" => {
            "BEGIN; DELETE FROM sessions; DELETE FROM distractions; DELETE FROM xp_events; DELETE FROM achievements; COMMIT;"
        }
        _ => return Err("Unknown data set".into()),
    };
    st.db.lock().unwrap().execute_batch(sql).map_err(err)?;
    touched(&app);
    Ok(())
}

#[tauri::command]
pub fn data_location(st: S) -> Option<String> {
    st.db.lock().unwrap().path().map(Into::into)
}

// ---- Settings and companion ----------------------------------------------------------------

#[tauri::command(async)]
pub fn save_settings(app: AppHandle, settings: Settings) -> Res<()> {
    let mode = settings.block_mode;
    let strict = app.state::<App>().core.lock().unwrap().settings.block_mode == BlockMode::Strict;
    if !strict || mode == BlockMode::Strict {
        return shell::save_settings(&app, settings);
    }
    // Everything else can change at once; leaving Strict may have to wait.
    shell::save_settings(&app, Settings { block_mode: BlockMode::Strict, ..settings })?;
    focus::loosen(&app, "Leaving Strict", move |app| {
        let now = app.state::<App>().core.lock().unwrap().settings.clone();
        shell::save_settings(app, Settings { block_mode: mode, ..now })
    })
}

/// Called when the companion stops moving. False means it is still being held.
#[tauri::command(async)]
pub fn companion_moved(app: AppHandle) -> bool {
    if win::mouse_down() {
        return false;
    }
    let at = app.get_webview_window("companion").and_then(|w| w.outer_position().ok());
    shell::place_companion(&app, at);
    true
}
#[tauri::command(async)]
pub fn companion_reset(app: AppHandle) {
    shell::place_companion(&app, None)
}
#[tauri::command(async)]
pub fn companion_menu(app: AppHandle, window: tauri::Window) -> Res<()> {
    shell::popup(&app, &window).map_err(err)
}
#[tauri::command(async)]
pub fn open_main(app: AppHandle, page: Option<String>) {
    shell::open_main(&app, page.as_deref())
}

#[tauri::command]
pub fn paw(st: S) -> Option<Paw> {
    st.reaction.lock().unwrap().paw.clone()
}
#[tauri::command(async)]
pub fn paw_landed(app: AppHandle) {
    blocker::land(&app)
}
#[tauri::command(async)]
pub fn paw_done(app: AppHandle) {
    blocker::land(&app);
    blocker::end(&app)
}
/// The real reach, aimed at Nudge’s own window, with nothing to close.
#[tauri::command(async)]
pub fn paw_preview(app: AppHandle) {
    let at = app.get_webview_window("main").and_then(|w| {
        let (p, s) = (w.outer_position().ok()?, w.outer_size().ok()?);
        Some((p.x as f64 + s.width as f64 * 0.5, p.y as f64 + s.height as f64 * 0.35))
    });
    shell::react(&app, "annoyed", "", 1800);
    blocker::reach(&app, at, Box::new(|| {}));
}
