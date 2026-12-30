//! Which site or program is blocked right now. Allow rules always win.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rule {
    #[serde(default)]
    pub id: i64,
    pub kind: String,
    pub pattern: String,
    pub allow: bool,
    pub category: Option<String>,
    pub enabled: bool,
}

/// Browsers the extension covers. Firefox is not one, so it can be blocked as an app.
pub const BROWSERS: [&str; 7] = [
    "chrome.exe", "msedge.exe", "brave.exe", "vivaldi.exe", "opera.exe", "chromium.exe", "arc.exe",
];
/// What people call a browser, for the ones websites can be opened in without Nudge knowing.
pub fn browser_name(exe: &str) -> Option<&'static str> {
    Some(match exe {
        "chrome.exe" => "Chrome",
        "msedge.exe" => "Edge",
        "brave.exe" => "Brave",
        "vivaldi.exe" => "Vivaldi",
        "opera.exe" => "Opera",
        "chromium.exe" => "Chromium",
        "arc.exe" => "Arc",
        "firefox.exe" => "Firefox",
        _ => return None,
    })
}
/// Closing these would take the desktop, or Nudge itself, down with them.
const PROTECTED: [&str; 9] = [
    "explorer.exe", "nudge.exe", "taskmgr.exe", "applicationframehost.exe", "shellexperiencehost.exe",
    "searchhost.exe", "startmenuexperiencehost.exe", "systemsettings.exe", "lockapp.exe",
];

/// Turns what a person pastes into `host` or `host/path`. The query goes, except the video in `watch?v=`:
/// without it, allowing one video would allow them all.
pub fn normalize_site(input: &str) -> Result<String, String> {
    let s = input.trim().to_lowercase();
    let s = s.split_once("://").map_or(s.as_str(), |(_, rest)| rest);
    let s = s.split('#').next().unwrap_or("");
    let (s, query) = s.split_once('?').unwrap_or((s, ""));
    let s = s.trim_end_matches('/');
    let (host, path) = s.split_once('/').unwrap_or((s, ""));
    let host = host.split(':').next().unwrap_or("");
    let host = host.strip_prefix("www.").or(host.strip_prefix("*.")).unwrap_or(host);
    let ok = host.contains('.')
        && host.len() <= 253
        && host.split('.').all(|l| !l.is_empty() && l.chars().all(|c| c.is_alphanumeric() || c == '-'));
    if !ok {
        return Err("Enter a website like youtube.com".into());
    }
    let video = query.split('&').find_map(|q| q.strip_prefix("v=")).filter(|v| !v.is_empty());
    match (host, path, video) {
        ("youtu.be", id, _) if !id.is_empty() => return Ok(format!("youtube.com/watch?v={id}")),
        (_, "watch", Some(id)) => return Ok(format!("{host}/watch?v={id}")),
        _ => {}
    }
    Ok(if path.is_empty() { host.into() } else { format!("{host}/{path}") })
}

pub fn normalize_app(input: &str) -> Result<String, String> {
    let name = input.trim().trim_matches('"').rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
    if name.is_empty() {
        return Err("Enter a program like steam.exe".into());
    }
    let name = if name.ends_with(".exe") { name } else { format!("{name}.exe") };
    if BROWSERS.contains(&name.as_str()) {
        return Err("Browsers can’t be blocked whole. Add the website instead.".into());
    }
    if PROTECTED.contains(&name.as_str()) {
        return Err("Windows needs that program, so Nudge won’t close it.".into());
    }
    Ok(name)
}

/// `address` is `host/path` with no scheme, and no query except `watch?v=`.
fn site_matches(pattern: &str, address: &str) -> bool {
    let (ph, pp) = pattern.split_once('/').unwrap_or((pattern, ""));
    let (h, p) = address.split_once('/').unwrap_or((address, ""));
    let host = h == ph || h.strip_suffix(ph).is_some_and(|r| r.ends_with('.'));
    host && (pp.is_empty() || p == pp || p.strip_prefix(pp).is_some_and(|r| r.starts_with(['/', '?'])))
}

pub fn applies(r: &Rule, kind: &str, category: &str) -> bool {
    r.enabled && r.kind == kind && r.category.as_deref().is_none_or(|c| c.eq_ignore_ascii_case(category))
}

/// The pattern that blocks this target, if any.
pub fn blocked_by(rules: &[Rule], kind: &str, target: &str, category: &str) -> Option<String> {
    let target = target.to_lowercase();
    let hit = |r: &&Rule| {
        applies(r, kind, category)
            && if kind == "site" { site_matches(&r.pattern, &target) } else { r.pattern == target }
    };
    if rules.iter().filter(|r| r.allow).any(|r| hit(&r)) {
        return None;
    }
    rules.iter().filter(|r| !r.allow).find(hit).map(|r| r.pattern.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(kind: &str, pattern: &str, allow: bool, category: Option<&str>) -> Rule {
        Rule { id: 0, kind: kind.into(), pattern: pattern.into(), allow, category: category.map(Into::into), enabled: true }
    }

    #[test]
    fn matches_subdomains_but_not_lookalikes() {
        let r = [rule("site", "x.com", false, None)];
        assert!(blocked_by(&r, "site", "x.com/home", "Study").is_some());
        assert!(blocked_by(&r, "site", "mobile.x.com", "Study").is_some());
        assert!(blocked_by(&r, "site", "netflix.com", "Study").is_none());
        assert!(blocked_by(&r, "site", "x.com.evil.org", "Study").is_none());
    }

    #[test]
    fn allow_wins_and_category_scopes() {
        let r = [
            rule("site", "youtube.com", false, None),
            rule("site", "youtube.com/playlist", true, None),
            rule("app", "steam.exe", false, Some("Study")),
        ];
        assert!(blocked_by(&r, "site", "youtube.com/watch", "Coding").is_some());
        assert!(blocked_by(&r, "site", "youtube.com/playlist", "Coding").is_none());
        assert!(blocked_by(&r, "site", "youtube.com/playlistfoo", "Coding").is_some());
        assert!(blocked_by(&r, "app", "Steam.exe", "Study").is_some());
        assert!(blocked_by(&r, "app", "steam.exe", "Coding").is_none());
    }

    #[test]
    fn one_video_is_not_every_video() {
        let one = normalize_site("https://www.youtube.com/watch?app=desktop&v=aB-1&t=9s").unwrap();
        assert_eq!(one, "youtube.com/watch?v=ab-1");
        assert_eq!(normalize_site("https://youtu.be/aB-1?si=x").unwrap(), one);
        let r = [rule("site", "youtube.com", false, None), rule("site", &one, true, None)];
        assert!(blocked_by(&r, "site", "youtube.com/watch?v=ab-1", "Study").is_none());
        assert!(blocked_by(&r, "site", "youtube.com/watch?v=ab-12", "Study").is_some());
        assert!(blocked_by(&r, "site", "youtube.com/watch", "Study").is_some());
        // A rule for the page itself still covers its videos.
        let r = [rule("site", "youtube.com/watch", false, None)];
        assert!(blocked_by(&r, "site", "youtube.com/watch?v=ab-1", "Study").is_some());
    }

    #[test]
    fn normalizes_and_refuses() {
        assert_eq!(normalize_site(" https://www.YouTube.com/feed/?a=1 ").unwrap(), "youtube.com/feed");
        assert!(normalize_site("youtube").is_err());
        assert!(normalize_site("a b.com").is_err());
        assert_eq!(normalize_app(r"C:\Games\Steam.exe").unwrap(), "steam.exe");
        assert!(normalize_app("chrome").is_err());
        assert_eq!(normalize_app("firefox").unwrap(), "firefox.exe");
        assert!(normalize_app("explorer.exe").is_err());
    }
}
