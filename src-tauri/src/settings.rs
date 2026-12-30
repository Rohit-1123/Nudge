use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BlockMode {
    Gentle,
    Normal,
    Strict,
}

/// One JSON document in the settings table. New fields only need a default.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub name: String,
    pub theme: String,
    pub launch_at_startup: bool,
    pub minimize_to_tray: bool,
    pub start_minimized: bool,
    pub notifications: bool,
    pub sounds: bool,
    pub auto_update: bool,
    pub voice: bool,
    pub volume: f64,
    pub ambience: String,
    pub ambience_volume: f64,
    pub weekly_recap: bool,
    pub onboarded: bool,

    pub character: String,
    pub variant: String,
    pub accessory: String,
    pub size: f64,
    pub opacity: f64,
    pub show_companion: bool,
    pub only_during_focus: bool,
    pub always_on_top: bool,
    pub click_through: bool,
    pub show_timer: bool,
    pub animations: bool,
    pub intensity: f64,

    pub pomodoro_min: u32,
    pub deep_min: u32,
    pub short_break_min: u32,
    pub long_break_min: u32,
    pub custom_min: u32,
    pub sessions_before_long: u32,
    pub auto_break: bool,
    pub auto_next: bool,
    /// Ask "Still there?" when the mouse and keyboard go quiet.
    pub away_check: bool,
    pub daily_goal_min: u32,
    pub default_category: String,

    pub block_mode: BlockMode,
    pub redirect: bool,
    /// Five-minute snoozes allowed in one session.
    pub snoozes: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            name: String::new(),
            theme: "system".into(),
            launch_at_startup: false,
            minimize_to_tray: true,
            start_minimized: false,
            notifications: true,
            sounds: true,
            auto_update: true,
            voice: true,
            volume: 0.5,
            ambience: "none".into(),
            ambience_volume: 0.4,
            weekly_recap: true,
            onboarded: false,
            character: "cat".into(),
            variant: "default".into(),
            accessory: "none".into(),
            size: 1.0,
            opacity: 1.0,
            show_companion: true,
            only_during_focus: false,
            always_on_top: true,
            click_through: false,
            show_timer: true,
            animations: true,
            intensity: 1.0,
            pomodoro_min: 25,
            deep_min: 90,
            short_break_min: 5,
            long_break_min: 15,
            custom_min: 45,
            sessions_before_long: 4,
            auto_break: false,
            auto_next: false,
            away_check: false,
            daily_goal_min: 120,
            default_category: "Study".into(),
            block_mode: BlockMode::Normal,
            redirect: false,
            snoozes: 1,
        }
    }
}

impl Settings {
    /// The webview is trusted code, but a hand-edited database is not.
    pub fn clamped(mut self) -> Self {
        for m in [
            &mut self.pomodoro_min,
            &mut self.deep_min,
            &mut self.short_break_min,
            &mut self.long_break_min,
            &mut self.custom_min,
        ] {
            *m = (*m).clamp(1, 480);
        }
        self.sessions_before_long = self.sessions_before_long.clamp(1, 12);
        self.daily_goal_min = self.daily_goal_min.clamp(5, 1440);
        self.size = if self.size.is_finite() { self.size.clamp(0.6, 1.8) } else { 1.0 };
        self.opacity = if self.opacity.is_finite() { self.opacity.clamp(0.3, 1.0) } else { 1.0 };
        self.intensity = if self.intensity.is_finite() { self.intensity.clamp(0.3, 1.5) } else { 1.0 };
        self.volume = if self.volume.is_finite() { self.volume.clamp(0.0, 1.0) } else { 0.5 };
        self.ambience_volume = if self.ambience_volume.is_finite() { self.ambience_volume.clamp(0.0, 1.0) } else { 0.4 };
        self.snoozes = self.snoozes.min(5);
        self.name = self.name.trim().chars().take(40).collect();
        self
    }
}
