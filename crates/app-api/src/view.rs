//! Shared view-model types. Field-for-field mirror of `src/types/index.ts` (the DTOs the Rust backend already
//! produces, serde camelCase). **Identical in every agent's copy - do not edit; define extras in your own module.**
//!
//! The "NEW" section at the bottom has types the web version does not have yet (history timeline for the
//! Statistics page).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PeriodKey {
    Day,
    Week,
    Month,
    Year,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PeriodOrCustom {
    Day,
    Week,
    Month,
    Year,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum Availability {
    Ok,
    NoDataYet,
    NotInstalled,
    Unavailable { reason: String },
    Error { message: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    pub reasoning: u64,
    /// Part of the total that came from estimated (not actual) events.
    pub estimated: u64,
    pub events: u64,
    /// Headline total, honouring the "count cached tokens in total" setting.
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentOverview {
    pub id: String,
    pub name: String,
    pub short: String,
    /// CSS-style hex colour, e.g. "#ff6a00".
    pub color: String,
    pub enabled: bool,
    pub availability: Availability,
    pub note: Option<String>,
    /// `None` = numbers must NOT be shown (print TOKEN DATA UNAVAILABLE, never 0).
    pub totals: Option<Totals>,
    pub last_event_utc_ms: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Range {
    pub start_utc_ms: i64,
    pub end_utc_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub period: PeriodOrCustom,
    pub range: Range,
    pub generated_at_utc_ms: i64,
    /// `None` when no agent has numbers.
    pub totals: Option<Totals>,
    pub agents: Vec<AgentOverview>,
    pub unavailable_agents: u32,
    pub any_data: bool,
    pub paused: bool,
    pub count_cached_in_total: bool,
    /// Agents whose history is being imported for the first time right now.
    pub importing_agents: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AnimationIntensity {
    Off,
    Low,
    Normal,
}

/// What the overlay animates while agents work (`Fire` is the original flame).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AnimationStyle {
    Fire,
    Hamster,
    Duck,
    Slots,
    Pig,
    Cat,
    Muncher,
    Spitter,
    Chicken,
    Snail,
    Panda,
    Octopus,
    Gum,
    Heartbeat,
    Tank,
    Equalizer,
    Warp,
    Shoggoth,
    Receipt,
    Pet,
    Paperclip,
    Blaster,
    Scope,
}

/// How sharp and smooth the animated scenes are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AnimationQuality {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Corner {
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub start_with_system: bool,
    pub always_on_top: bool,
    pub overlay_corner: Corner,
    pub overlay_x: Option<i32>,
    pub overlay_y: Option<i32>,
    pub compact_size: Option<(u32, u32)>,
    pub expanded_size: Option<(u32, u32)>,
    /// 0.0 = fully see-through (default) .. 1.0 = opaque panel.
    pub overlay_opacity: f32,
    /// 0.6 ..= 2.0 multiplier for the big count.
    pub token_text_size: f32,
    pub compact_mode: bool,
    pub show_overlay_in_taskbar: bool,
    pub polling_interval_secs: u32,
    pub enabled_agents: Vec<String>,
    pub project_detection: bool,
    pub paused: bool,
    pub theme: Theme,
    pub animation_intensity: AnimationIntensity,
    pub animation_style: AnimationStyle,
    pub animation_quality: AnimationQuality,
    pub show_input: bool,
    pub show_output: bool,
    pub show_cached: bool,
    pub count_cached_in_total: bool,
    /// 0 = Sunday .. 6 = Saturday.
    pub week_starts_on: u8,
    pub period: PeriodKey,
    pub database_location: Option<String>,
    pub retention_days: Option<u32>,
    pub shortcut_toggle: String,
    pub shortcut_expand: String,
    pub shortcut_focus: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub os: String,
    pub arch: String,
    pub data_dir: String,
    pub database_path: String,
    pub log_dir: String,
    /// Present when the database was damaged and rebuilt at start-up.
    pub database_notice: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayDiagnostics {
    pub visible: bool,
    pub minimized: bool,
    pub always_on_top_setting: bool,
    pub decorated: Option<bool>,
    pub os_reports_topmost: Option<bool>,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub scale_factor: Option<f32>,
    pub monitors: u32,
    pub platform_note: String,
}

// ---------------------------------------------------------------------------------------------------------------
// NEW: history timeline (the web Statistics page is still a placeholder; Phase 4 of the plan)
// ---------------------------------------------------------------------------------------------------------------

/// One bar of the timeline: a time bucket (hour for DAY, day for WEEK/MONTH, month for YEAR) with per-agent totals.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineBucket {
    pub start_utc_ms: i64,
    pub end_utc_ms: i64,
    /// Total tokens in the bucket (all agents, honouring the cached-in-total setting).
    pub total: u64,
    /// (agent id, tokens) for agents with data in this bucket. Sum equals `total`.
    pub by_agent: Vec<(String, u64)>,
}

/// Tokens used on one local calendar day, for the activity heat map. `date` is `YYYY-MM-DD`. Only days that had usage are
/// listed: a day that is missing had none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayTotal {
    pub date: String,
    pub total: u64,
}

/// The rolling usage window an agent is in right now (Claude Code: 5 hours). **An estimate** built from this computer's
/// own events: the provider's real figure is not stored on disk. The window opened with the first request after the previous
/// one ended and closes 5 hours later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageWindow {
    pub start_utc_ms: i64,
    pub resets_utc_ms: i64,
    /// Tokens inside the window, counted like the overview counts them.
    pub tokens: u64,
    pub events: u64,
}

/// History for the Statistics page. `buckets` is ascending by time and gap-free (empty buckets have total 0).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub period: PeriodOrCustom,
    pub range: Range,
    pub buckets: Vec<TimelineBucket>,
    /// Same as `Overview::totals` for this range.
    pub totals: Option<Totals>,
    /// Per-model totals: (model name, agent id, tokens).
    pub by_model: Vec<(String, String, u64)>,
    /// Per-project totals: (project name or "UNKNOWN PROJECT", tokens).
    pub by_project: Vec<(String, u64)>,
}

// ---------------------------------------------------------------------------------------------------------------
// ACCOUNTS: Agent -> Accounts -> Active account -> Usage (what the Accounts page shows and `agm` prints)
// ---------------------------------------------------------------------------------------------------------------

/// Whether an account can be used right now, as far as we know. Mirrors the core's `AuthState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthStateView {
    Valid,
    Expired,
    NotLoggedIn,
    Pending,
    Unknown,
}

impl AuthStateView {
    /// Short upper-case label for a tag.
    pub fn label(self) -> &'static str {
        match self {
            AuthStateView::Valid => "SIGNED IN",
            AuthStateView::Expired => "EXPIRED",
            AuthStateView::NotLoggedIn => "NOT SIGNED IN",
            AuthStateView::Pending => "SIGN-IN PENDING",
            AuthStateView::Unknown => "NOT CHECKED",
        }
    }

    /// Should the account offer "sign in again"?
    pub fn needs_sign_in(self) -> bool {
        matches!(self, AuthStateView::Expired | AuthStateView::NotLoggedIn | AuthStateView::Pending)
    }
}

/// Tokens in the five spans every account is shown over (the headline total, honouring "count cached tokens").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpanUsageView {
    pub day: u64,
    pub week: u64,
    pub month: u64,
    pub year: u64,
    pub lifetime: u64,
}

impl SpanUsageView {
    pub fn add(&self, o: &SpanUsageView) -> SpanUsageView {
        SpanUsageView {
            day: self.day.saturating_add(o.day),
            week: self.week.saturating_add(o.week),
            month: self.month.saturating_add(o.month),
            year: self.year.saturating_add(o.year),
            lifetime: self.lifetime.saturating_add(o.lifetime),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountView {
    pub account_id: String,
    pub label: String,
    /// The agent's own sign-in (cannot be removed) rather than one this app manages.
    pub is_default: bool,
    pub auth: AuthStateView,
    /// A short plain-language reason, never raw agent output.
    pub auth_detail: Option<String>,
    /// E-mail or user name the agent itself reported.
    pub identity: Option<String>,
    pub active: bool,
    pub checked_utc_ms: Option<i64>,
    pub last_used_utc_ms: Option<i64>,
    /// `None` = nothing has ever been recorded for this account (shown as "-", never as 0).
    pub usage: Option<SpanUsageView>,
}

/// Can this agent keep a second account, and if not, why not?
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SwitchingView {
    pub supported: bool,
    /// The documented environment variable that keeps accounts apart, when supported.
    pub mechanism: Option<String>,
    /// Why switching is unavailable, when it is.
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentAccountsView {
    pub agent_id: String,
    pub name: String,
    pub color: String,
    pub installed: bool,
    pub switching: SwitchingView,
    /// Sign-in methods the app can start for a new account (`standard`, `device-code`).
    pub login_methods: Vec<String>,
    /// The id of the account the agent is using now.
    pub active: Option<String>,
    pub accounts: Vec<AccountView>,
    /// Usage recorded by accounts that have since been removed (their history stays in every total).
    pub removed_usage: Option<SpanUsageView>,
    /// The agent's usage across all its accounts, removed ones included.
    pub total: Option<SpanUsageView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AccountsOverview {
    pub agents: Vec<AgentAccountsView>,
    /// Across every agent and account.
    pub total: Option<SpanUsageView>,
}
