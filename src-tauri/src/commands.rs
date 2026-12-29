use crate::{
    blocker::{self, Paw},
    bridge,
    db::{self, err, Res},
    focus::{self, App},
    rewards, rules,
    settings::Settings,
    shell,
    timer::Kind,
    update, win,
};
use rusqlite::params;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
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
    update::install(&app)
}

#[tauri::command]
pub fn bridge_info(app: AppHandle, st: S) -> Value {
    json!({
        "token": db::get::<String>(&st.db.lock().unwrap(), "token"),
        "browsers": st.browsers.load(Ordering::SeqCst),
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
    focus::start(&app, kind, category, task_id, minutes)
}
#[tauri::command(async)]
pub fn set_running(app: AppHandle, running: bool) {
    focus::set_running(&app, running)
}
#[tauri::command(async)]
pub fn stop(app: AppHandle) -> Res<()> {
    focus::stop(&app)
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

#[tauri::command]
pub fn category_delete(app: AppHandle, st: S, name: String) -> Res<()> {
    {
        let c = st.db.lock().unwrap();
        c.execute("DELETE FROM categories WHERE name = ? AND NOT builtin", [&name]).map_err(err)?;
        c.execute("DELETE FROM rules WHERE category = ?", [&name]).map_err(err)?;
    }
    touched(&app);
    Ok(())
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

#[tauri::command]
pub fn rule_add(app: AppHandle, st: S, kind: String, input: String, allow: bool, category: Option<String>) -> Res<()> {
    let pattern = if kind == "app" { rules::normalize_app(&input)? } else { rules::normalize_site(&input)? };
    if !db::add_rule(&st.db.lock().unwrap(), &kind, &pattern, allow, category.as_deref())? {
        return Err(format!("{pattern} is already on the list."));
    }
    rules_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn rule_toggle(app: AppHandle, st: S, id: i64, enabled: bool) -> Res<()> {
    st.db.lock().unwrap().execute("UPDATE rules SET enabled = ? WHERE id = ?", params![enabled, id]).map_err(err)?;
    rules_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn rule_delete(app: AppHandle, st: S, id: i64) -> Res<()> {
    st.db.lock().unwrap().execute("DELETE FROM rules WHERE id = ?", [id]).map_err(err)?;
    rules_changed(&app);
    Ok(())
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
    let mut out = serde_json::Map::new();
    {
        let c = st.db.lock().unwrap();
        for t in ["sessions", "tasks", "categories", "rules", "distractions", "xp_events", "achievements"] {
            out.insert(t.into(), Value::Array(db::rows(&c, &format!("SELECT * FROM {t}"), [])?));
        }
    }
    std::fs::write(&path, serde_json::to_string_pretty(&out).map_err(err)?).map_err(err)?;
    Ok(Some(path.display().to_string()))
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
    shell::save_settings(&app, settings)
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
