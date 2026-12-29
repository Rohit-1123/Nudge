use crate::{rules::Rule, settings::Settings, timer::Session};
use rusqlite::{params, types::ValueRef, Connection, OptionalExtension, Params};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Map, Value};
use std::path::Path;

pub type Res<T> = Result<T, String>;
pub fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Append new files here; `user_version` records how many have run.
const MIGRATIONS: [&str; 1] = [include_str!("../migrations/001_init.sql")];

pub fn open(path: &Path) -> Res<Connection> {
    let mut c = Connection::open(path).map_err(err)?;
    c.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;").map_err(err)?;
    migrate(&mut c)?;
    Ok(c)
}

fn migrate(c: &mut Connection) -> Res<()> {
    let done: usize = c.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).map_err(err)? as usize;
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(done) {
        let tx = c.transaction().map_err(err)?;
        tx.execute_batch(sql).map_err(err)?;
        tx.pragma_update(None, "user_version", (i + 1) as i64).map_err(err)?;
        tx.commit().map_err(err)?;
    }
    Ok(())
}

/// Rows as JSON objects keyed by column name; `src/lib/api.ts` holds the matching types.
pub fn rows(c: &Connection, sql: &str, p: impl Params) -> Res<Vec<Value>> {
    let mut st = c.prepare_cached(sql).map_err(err)?;
    let names: Vec<String> = st.column_names().into_iter().map(Into::into).collect();
    let it = st
        .query_map(p, |r| {
            let mut m = Map::new();
            for (i, n) in names.iter().enumerate() {
                let v = match r.get_ref(i)? {
                    ValueRef::Integer(n) => json!(n),
                    ValueRef::Real(n) => json!(n),
                    ValueRef::Text(t) => json!(String::from_utf8_lossy(t)),
                    _ => Value::Null,
                };
                m.insert(n.clone(), v);
            }
            Ok(Value::Object(m))
        })
        .map_err(err)?;
    it.collect::<Result<_, _>>().map_err(err)
}

pub fn int(c: &Connection, sql: &str, p: impl Params) -> Res<i64> {
    c.query_row(sql, p, |r| r.get::<_, Option<i64>>(0)).map(|v| v.unwrap_or(0)).map_err(err)
}

pub fn get<T: DeserializeOwned>(c: &Connection, key: &str) -> Option<T> {
    let s: Option<String> =
        c.query_row("SELECT value FROM settings WHERE key = ?", [key], |r| r.get(0)).optional().ok().flatten();
    s.and_then(|s| serde_json::from_str(&s).ok())
}

pub fn set<T: Serialize>(c: &Connection, key: &str, v: &T) -> Res<()> {
    let s = serde_json::to_string(v).map_err(err)?;
    c.execute("INSERT INTO settings VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = ?2", params![key, s])
        .map_err(err)?;
    Ok(())
}

pub fn settings(c: &Connection) -> Settings {
    get::<Settings>(c, "app").unwrap_or_default().clamped()
}

/// SQLite seeds its generator from the operating system, which saves a crypto dependency.
pub fn new_token(c: &Connection) -> Res<String> {
    let t: String = c.query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0)).map_err(err)?;
    set(c, "token", &t)?;
    Ok(t)
}

pub fn rules(c: &Connection) -> Res<Vec<Rule>> {
    let mut st = c
        .prepare_cached("SELECT id, kind, pattern, allow, category, enabled FROM rules ORDER BY pattern, category")
        .map_err(err)?;
    let it = st
        .query_map([], |r| {
            Ok(Rule {
                id: r.get(0)?,
                kind: r.get(1)?,
                pattern: r.get(2)?,
                allow: r.get(3)?,
                category: r.get(4)?,
                enabled: r.get(5)?,
            })
        })
        .map_err(err)?;
    it.collect::<Result<_, _>>().map_err(err)
}

pub fn add_rule(c: &Connection, kind: &str, pattern: &str, allow: bool, category: Option<&str>) -> Res<bool> {
    c.execute(
        "INSERT OR IGNORE INTO rules (kind, pattern, allow, category) VALUES (?, ?, ?, ?)",
        params![kind, pattern, allow, category],
    )
    .map(|n| n == 1)
    .map_err(err)
}

pub fn record_session(c: &Connection, s: &Session, completed: bool) -> Res<()> {
    c.execute(
        "INSERT INTO sessions (kind, category, task_id, started_at, ended_at, planned_secs, focus_secs, completed, day)
         VALUES (?1, ?2, (SELECT id FROM tasks WHERE id = ?3), ?4, unixepoch(), ?5, ?6, ?7, date('now', 'localtime'))",
        params![
            s.kind.as_str(),
            s.category,
            s.task_id,
            s.started_at,
            (s.planned_ms / 1000) as i64,
            (s.elapsed_ms / 1000) as i64,
            completed
        ],
    )
    .map_err(err)?;
    Ok(())
}

pub fn dashboard(c: &Connection) -> Res<Value> {
    let (streak, longest) = crate::rewards::streaks(c)?;
    Ok(json!({
        "todaySecs": int(c, "SELECT sum(focus_secs) FROM sessions WHERE day = date('now', 'localtime')", [])?,
        "todaySessions": int(c, "SELECT count(*) FROM sessions WHERE completed AND day = date('now', 'localtime')", [])?,
        "todayBlocked": int(c, "SELECT count(*) FROM distractions WHERE closed AND day = date('now', 'localtime')", [])?,
        "streak": streak,
        "longest": longest,
        "week": rows(c, "SELECT day, sum(focus_secs) secs FROM sessions
                         WHERE day > date('now', 'localtime', '-7 days') GROUP BY day", [])?,
        "recent": rows(c, "SELECT type, label, max(at) at, sum(secs) secs, max(flag) flag, count(*) count FROM (
              SELECT 'session' type, ended_at at, coalesce(t.title, s.category) label, focus_secs secs, completed flag
                FROM sessions s LEFT JOIN tasks t ON t.id = s.task_id
              UNION ALL SELECT 'distraction', at, target, 0, closed FROM distractions
              UNION ALL SELECT 'task', done_at, title, 0, 1 FROM tasks WHERE done_at IS NOT NULL
            ) GROUP BY type, label, date(at, 'unixepoch', 'localtime'), type = 'distraction' AND flag
              ORDER BY max(at) DESC LIMIT 5", [])?,
        "reward": crate::rewards::level(c)?,
    }))
}

pub fn analytics(c: &Connection, from: &str, to: &str) -> Res<Value> {
    let r = [from, to];
    let (streak, longest) = crate::rewards::streaks(c)?;
    let since = |modifier: &str| {
        int(c, &format!("SELECT sum(focus_secs) FROM sessions WHERE day >= date('now', 'localtime', {modifier})"), [])
    };
    Ok(json!({
        "today": since("'0 days'")?,
        "week": since("'-6 days', 'weekday 1'")?,
        "month": since("'start of month'")?,
        "streak": streak,
        "longest": longest,
        "secs": int(c, "SELECT sum(focus_secs) FROM sessions WHERE day BETWEEN ? AND ?", r)?,
        "completed": int(c, "SELECT count(*) FROM sessions WHERE completed AND day BETWEEN ? AND ?", r)?,
        "average": int(c, "SELECT CAST(avg(focus_secs) AS INTEGER) FROM sessions WHERE day BETWEEN ? AND ?", r)?,
        "blocked": int(c, "SELECT count(*) FROM distractions WHERE closed AND day BETWEEN ? AND ?", r)?,
        "tasksDone": int(c, "SELECT count(*) FROM tasks WHERE date(done_at, 'unixepoch', 'localtime') BETWEEN ? AND ?", r)?,
        "tasksOpen": int(c, "SELECT count(*) FROM tasks WHERE done_at IS NULL", [])?,
        "days": rows(c, "SELECT day, sum(focus_secs) secs FROM sessions WHERE day BETWEEN ? AND ? GROUP BY day", r)?,
        "categories": rows(c, "SELECT category name, sum(focus_secs) secs FROM sessions WHERE day BETWEEN ? AND ?
                               GROUP BY category ORDER BY secs DESC", r)?,
        "targets": rows(c, "SELECT target, kind, count(*) count FROM distractions WHERE day BETWEEN ? AND ?
                            GROUP BY kind, target ORDER BY count DESC LIMIT 6", r)?,
        "best": rows(c, "SELECT day, sum(focus_secs) secs FROM sessions GROUP BY day ORDER BY secs DESC LIMIT 1", [])?.first(),
        "heatmap": rows(c, "SELECT day, sum(focus_secs) secs FROM sessions
                            WHERE day > date('now', 'localtime', '-182 days') GROUP BY day", [])?,
        "history": rows(c, "SELECT s.id, kind, s.category, t.title task, started_at, focus_secs, planned_secs, completed
                            FROM sessions s LEFT JOIN tasks t ON t.id = s.task_id
                            WHERE day BETWEEN ? AND ? ORDER BY ended_at DESC LIMIT 100", r)?,
    }))
}

/// The Monday-to-Sunday week `back` weeks before this one.
pub fn recap(c: &Connection, back: u32) -> Res<Value> {
    let (from, to): (String, String) = c
        .query_row(
            "SELECT date(m), date(m, '+6 days') FROM (SELECT date('now', 'localtime', '-6 days', 'weekday 1', ?) m)",
            [format!("-{} days", back * 7)],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(err)?;
    let r = [&from, &to];
    let first = |sql: &str| rows(c, sql, r).map(|v| v.into_iter().next());
    Ok(json!({
        "secs": int(c, "SELECT sum(focus_secs) FROM sessions WHERE day BETWEEN ? AND ?", r)?,
        "previous": int(c, "SELECT sum(focus_secs) FROM sessions WHERE day BETWEEN date(?, '-7 days') AND date(?, '-7 days')", r)?,
        "sessions": int(c, "SELECT count(*) FROM sessions WHERE completed AND day BETWEEN ? AND ?", r)?,
        "tasksDone": int(c, "SELECT count(*) FROM tasks WHERE date(done_at, 'unixepoch', 'localtime') BETWEEN ? AND ?", r)?,
        "days": rows(c, "SELECT day, sum(focus_secs) secs FROM sessions WHERE day BETWEEN ? AND ? GROUP BY day", r)?,
        "best": first("SELECT day, sum(focus_secs) secs FROM sessions WHERE day BETWEEN ? AND ? GROUP BY day ORDER BY secs DESC LIMIT 1")?,
        "category": first("SELECT category name, sum(focus_secs) secs FROM sessions WHERE day BETWEEN ? AND ? GROUP BY category ORDER BY secs DESC LIMIT 1")?,
        "target": first("SELECT target, count(*) count FROM distractions WHERE day BETWEEN ? AND ? GROUP BY target ORDER BY count DESC LIMIT 1")?,
        "from": from,
        "to": to,
    }))
}

#[cfg(test)]
pub fn memory() -> Connection {
    let mut c = Connection::open_in_memory().unwrap();
    c.execute_batch("PRAGMA foreign_keys = ON").unwrap();
    migrate(&mut c).unwrap();
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_once_and_every_report_runs_empty() {
        let mut c = memory();
        migrate(&mut c).unwrap();
        assert_eq!(dashboard(&c).unwrap()["todaySecs"], 0);
        assert!(analytics(&c, "2000-01-01", "2100-01-01").unwrap()["best"].is_null());
    }

    #[test]
    fn week_starts_on_monday() {
        let c = memory();
        // The analytics modifier must land on this week's Monday from any weekday.
        for (day, monday) in [("2026-12-28", "2026-12-28"), ("2026-12-29", "2026-12-28"), ("2027-01-03", "2026-12-28")] {
            let got: String = c
                .query_row("SELECT date(?, '-6 days', 'weekday 1')", [day], |r| r.get(0))
                .unwrap();
            assert_eq!(got, monday);
        }
    }

    #[test]
    fn deleting_a_task_keeps_its_focus_time() {
        let c = memory();
        c.execute("INSERT INTO tasks (id, title, category) VALUES (7, 'Essay', 'Study')", []).unwrap();
        let s = Session {
            kind: crate::timer::Kind::Pomodoro, category: "Study".into(), task_id: Some(7), started_at: 0,
            planned_ms: 60_000, elapsed_ms: 60_000, running: false,
        };
        record_session(&c, &s, true).unwrap();
        c.execute("DELETE FROM tasks", []).unwrap();
        record_session(&c, &s, true).unwrap();
        assert_eq!(dashboard(&c).unwrap()["todaySecs"], 120);
    }

    #[test]
    fn recent_activity_has_one_line_per_thing() {
        let c = memory();
        for closed in [1, 1, 1, 0] {
            c.execute("INSERT INTO distractions (kind, target, closed) VALUES ('site', 'x.com', ?)", [closed]).unwrap();
        }
        let d = dashboard(&c).unwrap();
        let mut counts: Vec<_> = d["recent"].as_array().unwrap().iter().map(|r| r["count"].as_i64().unwrap()).collect();
        counts.sort();
        assert_eq!(counts, [1, 3]);
        assert_eq!(d["todayBlocked"], 3);
    }

    #[test]
    fn a_rule_is_only_added_once() {
        let c = memory();
        assert!(add_rule(&c, "site", "x.com", false, None).unwrap());
        assert!(!add_rule(&c, "site", "x.com", false, None).unwrap());
        assert!(add_rule(&c, "site", "x.com", false, Some("Study")).unwrap());
    }
}
