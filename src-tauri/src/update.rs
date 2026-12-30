//! Signed updates from GitHub Releases. Downloads quietly, then waits for the person to restart.
use crate::{db::Res, focus::{self, App}, shell};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

pub struct Ready {
    update: Update,
    installer: Vec<u8>,
}

pub fn ready(app: &AppHandle) -> Option<String> {
    app.state::<App>().update.lock().unwrap().as_ref().map(|r| r.update.version.clone())
}

/// The version now waiting to install, or nothing when this is the newest.
pub async fn check(app: &AppHandle) -> Res<Option<String>> {
    if let Some(v) = ready(app) {
        return Ok(Some(v));
    }
    let fail = |e: tauri_plugin_updater::Error| format!("Couldn’t get updates: {e}");
    let Some(update) = app.updater().map_err(fail)?.check().await.map_err(fail)? else { return Ok(None) };
    // The plugin rejects anything not signed with the key in tauri.conf.json.
    let installer = update.download(|_, _| {}, || {}).await.map_err(fail)?;
    let version = update.version.clone();
    *app.state::<App>().update.lock().unwrap() = Some(Ready { update, installer });
    let _ = app.emit("update", &version);
    Ok(Some(version))
}

/// Closes Nudge, installs and reopens it. A running session is paused first and comes back.
pub fn install(app: &AppHandle) -> Res<()> {
    let ready = app.state::<App>().update.lock().unwrap().take();
    let Some(r) = ready else { return Err("There is no update to install.".into()) };
    focus::set_running(app, false);
    // On success this never returns. After a failure, keep the download so they can try again.
    let result = r.update.install(&r.installer).map_err(|e| format!("Couldn’t install the update: {e}"));
    *app.state::<App>().update.lock().unwrap() = Some(r);
    result
}

/// Shortly after launch, then once a day.
pub fn watch(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(10)).await;
        loop {
            let on = app.state::<App>().core.lock().unwrap().settings.auto_update;
            if on && ready(&app).is_none() {
                match check(&app).await {
                    Ok(Some(v)) => shell::notify(&app, "Update ready", &format!("Restart Nudge to get version {v}.")),
                    Ok(None) => {}
                    Err(e) => log!("{e}"), // often just offline
                }
            }
            tokio::time::sleep(Duration::from_secs(24 * 60 * 60)).await;
        }
    });
}
