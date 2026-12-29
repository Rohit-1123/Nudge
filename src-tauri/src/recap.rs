//! Tells people their week is ready: from Sunday 6 pm, or the next time Nudge is open after that.
use crate::{db::{self, err, int, Res}, focus::App, shell};
use rusqlite::Connection;
use std::time::Duration;
use tauri::{AppHandle, Manager};

/// The Monday of the newest finished week, and how many weeks back it is. `now` is local time.
fn newest(c: &Connection, now: &str) -> Res<(String, u32)> {
    let back = int(c, "SELECT NOT (strftime('%w', ?1) = '0' AND strftime('%H', ?1) >= '18')", [now])? as u32;
    c.query_row("SELECT date(?, '-6 days', 'weekday 1', ?)", [now, &format!("-{} days", back * 7)], |r| r.get(0))
        .map(|monday| (monday, back))
        .map_err(err)
}

/// Weeks back to announce, once per week and only if there is something to tell.
fn due(c: &Connection, now: &str) -> Res<Option<u32>> {
    let (monday, back) = newest(c, now)?;
    let told = db::get::<String>(c, "recap").is_some_and(|m| m == monday);
    let any = int(c, "SELECT count(*) FROM sessions WHERE day BETWEEN ?1 AND date(?1, '+6 days')", [&monday])? > 0;
    if told || !any {
        return Ok(None);
    }
    db::set(c, "recap", &monday)?;
    Ok(Some(back))
}

pub fn watch(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(15)).await;
        loop {
            let ready = {
                let st = app.state::<App>();
                let core = st.core.lock().unwrap();
                // Never in the middle of a session.
                if core.settings.weekly_recap && core.settings.onboarded && core.timer.session.is_none() {
                    let c = st.db.lock().unwrap();
                    c.query_row("SELECT datetime('now', 'localtime')", [], |r| r.get::<_, String>(0))
                        .map_err(err)
                        .and_then(|now| due(&c, &now))
                } else {
                    Ok(None)
                }
            };
            match ready {
                Ok(Some(back)) => {
                    shell::offer(&app, "happy", "Your week is ready", 20_000, Some(("Show me", &format!("recap/{back}"))));
                    shell::notify(&app, "Your week is ready", "See your total, your best day and your top distraction.");
                }
                Ok(None) => {}
                Err(e) => eprintln!("nudge: weekly recap: {e}"),
            }
            tokio::time::sleep(Duration::from_secs(60 * 60)).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_each_week_once_after_sunday_evening() {
        let c = db::memory();
        // Monday 28 December 2026 to Sunday 3 January 2027
        assert_eq!(due(&c, "2027-01-03 19:00:00").unwrap(), None);
        c.execute(
            "INSERT INTO sessions (kind, category, started_at, ended_at, planned_secs, focus_secs, completed, day)
             VALUES ('pomodoro', 'Study', 0, 0, 1500, 1500, 1, '2026-12-30')",
            [],
        )
        .unwrap();
        assert_eq!(due(&c, "2027-01-03 17:59:00").unwrap(), None);
        assert_eq!(due(&c, "2027-01-03 18:00:00").unwrap(), Some(0));
        assert_eq!(due(&c, "2027-01-03 19:00:00").unwrap(), None);
        assert_eq!(due(&c, "2027-01-05 09:00:00").unwrap(), None);
        c.execute("DELETE FROM settings", []).unwrap();
        assert_eq!(due(&c, "2027-01-05 09:00:00").unwrap(), Some(1));
        assert_eq!(due(&c, "2027-01-12 09:00:00").unwrap(), None);
    }
}
