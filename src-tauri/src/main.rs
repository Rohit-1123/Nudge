#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Prints like `eprintln!`, and keeps it: the installed app has no console.
macro_rules! log {
    ($($t:tt)*) => { crate::win::log(&format!($($t)*)) };
}

mod blocker;
mod bridge;
mod commands;
mod db;
mod recap;
mod focus;
mod rewards;
mod rules;
mod settings;
mod shell;
mod timer;
mod update;
mod win;

use tauri::{Manager, RunEvent, WindowEvent};

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| shell::open_main(app, None)))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            commands::boot, commands::update_check, commands::update_install, commands::bridge_info, commands::bridge_new_token,
            commands::start, commands::set_running, commands::stop, commands::extend, commands::stay,
            commands::tasks, commands::task_save, commands::task_done, commands::task_delete,
            commands::categories, commands::category_add, commands::category_delete,
            commands::rules_list, commands::rule_add, commands::rule_toggle, commands::rule_delete,
            commands::rules_import, commands::pick_program,
            commands::dashboard, commands::recap, commands::snooze, commands::analytics, commands::rewards_overview,
            commands::export_data, commands::restore_data, commands::clear_data, commands::data_location,
            commands::save_settings, commands::companion_moved, commands::companion_reset, commands::companion_menu,
            commands::open_main, commands::paw, commands::paw_landed, commands::paw_done, commands::paw_preview,
        ])
        .on_menu_event(|app, e| {
            // Off the main thread: starting a session may open the paw window, which would deadlock here.
            let (app, id) = (app.clone(), e.id().0.clone());
            std::thread::spawn(move || shell::on_menu(&app, &id));
        })
        .on_window_event(|w, e| {
            if let (WindowEvent::CloseRequested { api, .. }, "main") = (e, w.label()) {
                let app = w.app_handle();
                api.prevent_close();
                if app.state::<focus::App>().core.lock().unwrap().settings.minimize_to_tray {
                    let _ = w.hide();
                } else {
                    let _ = focus::ask_quit(app);
                }
            }
        })
        .setup(|app| {
            if let Err(e) = setup(app) {
                fail(&e.to_string());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .unwrap_or_else(|e| fail(&e.to_string()));

    app.run(|app, e| {
        if let RunEvent::Exit = e {
            // Leaves the session paused, ready to pick up next time.
            focus::set_running(app, false);
        }
    });
}

fn fail(e: &str) -> ! {
    log!("could not start: {e}");
    win::alert(&format!("Nudge couldn’t start.\n\n{e}"));
    std::process::exit(1)
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // Development keeps its own database, away from the installed app's.
    let mut dir = app.path().app_data_dir()?;
    if cfg!(debug_assertions) {
        dir.push("dev");
    }
    std::fs::create_dir_all(&dir)?;
    win::open_log(&dir);
    std::panic::set_hook(Box::new(|p| log!("{p}")));
    let file = dir.join("nudge.db");
    let db = db::open(&file).map_err(|e| format!("It can’t open your data: {e}\n\n{}", file.display()))?;
    app.manage(focus::App::new(db)?);

    let h = app.handle();
    shell::build_tray(h)?;
    shell::build_companion(h)?;
    if !app.state::<focus::App>().core.lock().unwrap().settings.start_minimized {
        shell::open_main(h, None);
    }
    bridge::serve(h.clone());
    focus::run_clock(h.clone());
    recap::watch(h.clone());
    if !cfg!(debug_assertions) {
        update::watch(h.clone());
    }

    let (tx, rx) = std::sync::mpsc::channel();
    win::watch_foreground(tx);
    let watcher = h.clone();
    std::thread::spawn(move || rx.iter().for_each(|w| blocker::foreground_changed(&watcher, w)));
    Ok(())
}
