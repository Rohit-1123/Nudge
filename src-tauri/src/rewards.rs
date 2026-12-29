use crate::{db::*, timer::Session};
use rusqlite::{params, Connection};
use serde_json::{json, Value};

pub struct Achievement {
    pub id: &'static str,
    pub name: &'static str,
    pub how: &'static str,
    pub target: i64,
}
const fn a(id: &'static str, name: &'static str, how: &'static str, target: i64) -> Achievement {
    Achievement { id, name, how, target }
}
pub const ACHIEVEMENTS: [Achievement; 9] = [
    a("first", "First Focus Session", "Finish a focus session", 1),
    a("hour", "One Hour of Focus", "Focus for 1 hour in total", 60),
    a("five_hours", "Five Hours of Focus", "Focus for 5 hours in total", 300),
    a("distraction_free", "Distraction Free", "Finish 25 minutes or more without a distraction", 1),
    a("streak_3", "Three-Day Streak", "Focus 3 days in a row", 3),
    a("streak_7", "Seven-Day Streak", "Focus 7 days in a row", 7),
    a("streak_30", "Thirty-Day Streak", "Focus 30 days in a row", 30),
    a("night_owl", "Night Owl", "Finish a session you started after 10 pm", 1),
    a("early_bird", "Early Bird", "Finish a session you started between 4 and 8 am", 1),
];

const GOAL_XP: i64 = 50;
/// Total XP needed to reach a level: 0, 100, 300, 600, 1000…
fn threshold(level: i64) -> i64 {
    50 * level * (level - 1)
}
fn level_for(xp: i64) -> i64 {
    (1..).find(|l| threshold(l + 1) > xp).unwrap_or(1)
}

pub fn level(c: &Connection) -> Res<Value> {
    let xp = int(c, "SELECT sum(amount) FROM xp_events", [])?;
    let l = level_for(xp);
    Ok(json!({ "xp": xp, "level": l, "from": threshold(l), "to": threshold(l + 1) }))
}

/// Current and longest streak. One day off is forgiven in any seven, and today is never held against you.
pub fn streaks(c: &Connection) -> Res<(i64, i64)> {
    let mut st = c
        .prepare_cached("SELECT DISTINCT CAST(julianday(day) AS INTEGER) FROM sessions WHERE completed ORDER BY 1")
        .map_err(err)?;
    let days: Vec<i64> =
        st.query_map([], |r| r.get(0)).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    let today = int(c, "SELECT CAST(julianday(date('now', 'localtime')) AS INTEGER)", [])?;
    Ok(streaks_of(&days, today))
}

fn streaks_of(days: &[i64], today: i64) -> (i64, i64) {
    let (mut run, mut longest, mut prev, mut rest) = (0, 0, None::<i64>, None::<i64>);
    let forgivable = |missed: i64, rest: Option<i64>| rest.is_none_or(|r| missed - r >= 7);
    for &d in days {
        match prev.map(|p| d - p) {
            Some(1) => run += 1,
            Some(2) if forgivable(d - 1, rest) => {
                rest = Some(d - 1);
                run += 1;
            }
            _ => {
                run = 1;
                rest = None;
            }
        }
        longest = longest.max(run);
        prev = Some(d);
    }
    let alive = prev.is_some_and(|p| today - p <= 1 || (today - p == 2 && forgivable(today - 1, rest)));
    (if alive { run } else { 0 }, longest)
}

fn progress(c: &Connection, id: &str) -> Res<i64> {
    let hours = |cond: &str| {
        int(
            c,
            &format!(
                "SELECT count(*) FROM sessions
                 WHERE completed AND CAST(strftime('%H', started_at, 'unixepoch', 'localtime') AS INTEGER) {cond}"
            ),
            [],
        )
    };
    match id {
        "first" => int(c, "SELECT count(*) FROM sessions WHERE completed", []),
        "hour" | "five_hours" => int(c, "SELECT sum(focus_secs) / 60 FROM sessions", []),
        "distraction_free" => int(
            c,
            "SELECT count(*) FROM sessions s WHERE completed AND focus_secs >= 1500
             AND NOT EXISTS (SELECT 1 FROM distractions d WHERE d.at BETWEEN s.started_at AND s.ended_at)",
            [],
        ),
        "night_owl" => hours("NOT BETWEEN 4 AND 21"),
        "early_bird" => hours("BETWEEN 4 AND 7"),
        _ => Ok(streaks(c)?.1),
    }
}

pub fn overview(c: &Connection) -> Res<Value> {
    let mut list = vec![];
    for a in &ACHIEVEMENTS {
        let at = int(c, "SELECT max(unlocked_at) FROM achievements WHERE id = ?", [a.id])?;
        list.push(json!({
            "id": a.id, "name": a.name, "how": a.how, "target": a.target,
            "progress": progress(c, a.id)?.min(a.target), "unlockedAt": (at > 0).then_some(at),
        }));
    }
    let (streak, longest) = streaks(c)?;
    Ok(json!({ "reward": level(c)?, "achievements": list, "streak": streak, "longest": longest }))
}

#[derive(Default, Debug)]
pub struct Earned {
    pub xp: i64,
    pub goal: bool,
    pub level_up: Option<i64>,
    pub achievements: Vec<&'static str>,
}

/// Run after a session is recorded. Stopping early costs nothing; it just earns no session XP.
pub fn award(c: &Connection, s: &Session, completed: bool, goal_min: u32) -> Res<Earned> {
    let mut e = Earned::default();
    let before = int(c, "SELECT sum(amount) FROM xp_events", [])?;
    if completed {
        e.xp = (s.elapsed_ms / 60_000).max(1) as i64;
        c.execute("INSERT INTO xp_events (amount, reason) VALUES (?, 'session')", [e.xp]).map_err(err)?;
    }
    let today = int(c, "SELECT sum(focus_secs) FROM sessions WHERE day = date('now', 'localtime')", [])?;
    if today >= goal_min as i64 * 60 {
        // The partial unique index makes this once a day.
        e.goal = c
            .execute("INSERT OR IGNORE INTO xp_events (amount, reason) VALUES (?, 'goal')", [GOAL_XP])
            .map_err(err)?
            == 1;
        e.xp += if e.goal { GOAL_XP } else { 0 };
    }
    let now = level_for(before + e.xp);
    e.level_up = (now > level_for(before)).then_some(now);
    for a in &ACHIEVEMENTS {
        if progress(c, a.id)? >= a.target
            && c.execute("INSERT OR IGNORE INTO achievements (id) VALUES (?)", params![a.id]).map_err(err)? == 1
        {
            e.achievements.push(a.name);
        }
    }
    Ok(e)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timer::Kind;

    #[test]
    fn levels() {
        assert_eq!([0, 99, 100, 299, 300, 600].map(level_for), [1, 1, 2, 2, 3, 4]);
    }

    #[test]
    fn streak_forgives_one_day_a_week() {
        assert_eq!(streaks_of(&[], 10), (0, 0));
        assert_eq!(streaks_of(&[8, 9], 10), (2, 2));
        assert_eq!(streaks_of(&[1, 2, 4, 5], 5), (4, 4));
        assert_eq!(streaks_of(&[1, 2, 4, 6], 6), (1, 3));
        assert_eq!(streaks_of(&[1, 2, 3], 6), (0, 3));
        assert_eq!(streaks_of(&[1, 2, 3], 5), (3, 3));
    }

    #[test]
    fn goal_and_achievements_pay_once() {
        let c = memory();
        let s = Session {
            kind: Kind::Pomodoro, category: "Study".into(), task_id: None,
            started_at: int(&c, "SELECT unixepoch() - 1500", []).unwrap(),
            planned_ms: 1_500_000, elapsed_ms: 1_500_000, running: false,
        };
        record_session(&c, &s, true).unwrap();
        let e = award(&c, &s, true, 25).unwrap();
        assert!(e.goal && e.xp == 75);
        assert!(e.achievements.contains(&"First Focus Session") && e.achievements.contains(&"Distraction Free"));
        record_session(&c, &s, true).unwrap();
        let e = award(&c, &s, true, 25).unwrap();
        assert!(!e.goal && e.xp == 25 && e.level_up == Some(2));
        assert!(!e.achievements.contains(&"First Focus Session"));
    }
}
