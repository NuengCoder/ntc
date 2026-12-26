//! Global and local configuration system for ntc.
//! Manages persistent settings (output path, depth, themes, teleports),
//! ignore/care filtering, run aliases, and the global singleton pattern.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

/// QSC (Quick Short Command) hotkey configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QscHotkey {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub key: String,
}

/// A `serve` sub-service with its own defaults (`files`, `http-server`, `chess`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServeService {
    Files,
    Http,
    Chess,
    Git,
    Arc,
    Theme,
    Ndb,
    Backup,
    Fake,
    Config,
    Mdview,
    Ral,
    Ran,
    Mycom,
    Calmath,
    Igcare,
    Deadlock,
    Tutorial,
    Network,
    Editor,
    Xo,
    Nsheet,
    Ndoc,
    Nppt,
}

impl ServeService {
    /// Parse a user-supplied service name (`files` | `http-server` | `chess`).
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "files" => Some(ServeService::Files),
            "http-server" | "http" => Some(ServeService::Http),
            "chess" => Some(ServeService::Chess),
            "xo" => Some(ServeService::Xo),
            "nsheet" => Some(ServeService::Nsheet),
            "ndoc" => Some(ServeService::Ndoc),
            "nppt" => Some(ServeService::Nppt),
            "git" => Some(ServeService::Git),
            "arc" => Some(ServeService::Arc),
            "theme" => Some(ServeService::Theme),
            "ndb" => Some(ServeService::Ndb),
            "backup" => Some(ServeService::Backup),
            "fake" => Some(ServeService::Fake),
            "config" => Some(ServeService::Config),
            "mdview" | "md" => Some(ServeService::Mdview),
            "ral" => Some(ServeService::Ral),
            "ran" => Some(ServeService::Ran),
            "mycom" => Some(ServeService::Mycom),
            "calmath" | "cal-math" => Some(ServeService::Calmath),
            "igcare" => Some(ServeService::Igcare),
            "deadlock" => Some(ServeService::Deadlock),
            "tutorial" => Some(ServeService::Tutorial),
            "network" => Some(ServeService::Network),
            "editor" => Some(ServeService::Editor),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ServeService::Files => "files",
            ServeService::Http => "http-server",
            ServeService::Chess => "chess",
            ServeService::Xo => "xo",
            ServeService::Nsheet => "nsheet",
            ServeService::Ndoc => "ndoc",
            ServeService::Nppt => "nppt",
            ServeService::Git => "git",
            ServeService::Arc => "arc",
            ServeService::Theme => "theme",
            ServeService::Ndb => "ndb",
            ServeService::Backup => "backup",
            ServeService::Fake => "fake",
            ServeService::Config => "config",
            ServeService::Mdview => "mdview",
            ServeService::Ral => "ral",
            ServeService::Ran => "ran",
            ServeService::Mycom => "mycom",
            ServeService::Calmath => "calmath",
            ServeService::Igcare => "igcare",
            ServeService::Deadlock => "deadlock",
            ServeService::Tutorial => "tutorial",
            ServeService::Network => "network",
        ServeService::Editor => "editor",
        }
    }
}

/// Per-service `serve` defaults (port + bind). Managed via
/// `serve config <service> [--port-default N] [--bind-default ADDR]`
/// (alias: `config serve …`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ServeServiceConfig {
    #[serde(default = "default_serve_port")]
    pub port: u16,
    #[serde(default = "default_serve_bind")]
    pub bind: String,
}

/// Per-service `serve` defaults container.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ServeConfig {
    #[serde(default = "default_serve_files")]
    pub files: ServeServiceConfig,
    #[serde(default = "default_serve_http")]
    pub http_server: ServeServiceConfig,
    #[serde(default = "default_serve_chess")]
    pub chess: ServeServiceConfig,
    /// `serve xo` is a local game server like chess; loopback by default.
    #[serde(default = "default_serve_xo")]
    pub xo: ServeServiceConfig,
    /// `serve nsheet` can save edited CSV/TSV/JSON files, so it starts on
    /// loopback unless the user opts into the LAN.
    #[serde(default = "default_serve_nsheet")]
    pub nsheet: ServeServiceConfig,
    /// `serve ndoc` edits DOCX/HTML/Markdown/TXT files, so it starts on
    /// loopback unless the user opts into the LAN.
    #[serde(default = "default_serve_ndoc")]
    pub ndoc: ServeServiceConfig,
    /// `serve nppt` is a read-only PowerPoint viewer web UI.
    #[serde(default = "default_serve_nppt")]
    pub nppt: ServeServiceConfig,
    #[serde(default = "default_serve_git")]
    pub git: ServeServiceConfig,
    #[serde(default = "default_serve_arc")]
    pub arc: ServeServiceConfig,
    #[serde(default = "default_serve_theme")]
    pub theme: ServeServiceConfig,
    /// `serve ndb` defaults to loopback: the database is content, not a
    /// shared drive, so it is never exposed to the LAN by accident.
    #[serde(default = "default_serve_ndb")]
    pub ndb: ServeServiceConfig,
    /// `serve fake` generates data only; keep it local unless asked otherwise.
    /// `serve backup` can restore or delete project files, so it is local-only
    /// unless the user deliberately binds it to the LAN.
    #[serde(default = "default_serve_backup")]
    pub backup: ServeServiceConfig,
    #[serde(default = "default_serve_fake")]
    pub fake: ServeServiceConfig,
    /// `serve config` writes the global config, so it stays local by default.
    #[serde(default = "default_serve_service_config")]
    pub config: ServeServiceConfig,
    /// `serve mdview` writes markdown files in the folder it serves, so it is
    /// loopback-only unless the user opts into the LAN.
    #[serde(default = "default_serve_mdview")]
    pub mdview: ServeServiceConfig,
    /// `serve ral` exposes the user's alias store; keep it local by default.
    #[serde(default = "default_serve_ral")]
    pub ral: ServeServiceConfig,
    /// `serve ran` will eventually run project commands; start local-only.
    #[serde(default = "default_serve_ran")]
    pub ran: ServeServiceConfig,
    /// `serve mycom` exposes this machine's process table and environment, so
    /// it stays local unless the user deliberately shares it.
    #[serde(default = "default_serve_mycom")]
    pub mycom: ServeServiceConfig,
    /// `serve calmath` is a stateless calculator (no host data, nothing
    /// written), so it keeps its own default port like every other service.
    #[serde(default = "default_serve_calmath")]
    pub calmath: ServeServiceConfig,
    /// `serve igcare` can rewrite the ignore/care stores, so it starts on
    /// loopback; a non-loopback bind keeps the page read-only.
    #[serde(default = "default_serve_igcare")]
    pub igcare: ServeServiceConfig,
    /// `serve deadlock` serves the encrypted vault; loopback only, always.
    #[serde(default = "default_serve_deadlock")]
    pub deadlock: ServeServiceConfig,
    /// `serve tutorial` shows the lesson catalogue and where the lab lives, so
    /// it starts on loopback; nothing is ever written from the page.
    #[serde(default = "default_serve_tutorial")]
    pub tutorial: ServeServiceConfig,
    /// `serve network` sends requests from this machine, so it starts on
    /// loopback: a shared bind would turn it into an open proxy.
    #[serde(default = "default_serve_network")]
    pub network: ServeServiceConfig,
    /// `serve editor` reads, writes and runs a terminal in the workspace, so
    /// it starts on loopback; a non-loopback bind refuses writes/terminal/exec.
    #[serde(default = "default_serve_editor")]
    pub editor: ServeServiceConfig,
}

/// One column of a `fake` group: the output column name (`alias`) plus the
/// generator `type` that fills it. Serialized as `{ alias = "…", type = "…" }`.
/// A trailing `!` in the CLI spec sets `unique`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FakeColumn {
    pub alias: String,
    #[serde(rename = "type")]
    pub type_name: String,
    /// When true, the generated values for this column must be unique across
    /// all rows (`fake group add … [col as type !]`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub unique: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

impl FakeColumn {
    pub fn new(alias: impl Into<String>, type_name: impl Into<String>) -> Self {
        FakeColumn {
            alias: alias.into(),
            type_name: type_name.into(),
            unique: false,
        }
    }
}

impl ServeConfig {
    pub fn for_service(&self, svc: ServeService) -> &ServeServiceConfig {
        match svc {
            ServeService::Files => &self.files,
            ServeService::Http => &self.http_server,
            ServeService::Chess => &self.chess,
            ServeService::Xo => &self.xo,
            ServeService::Nsheet => &self.nsheet,
            ServeService::Ndoc => &self.ndoc,
            ServeService::Nppt => &self.nppt,
            ServeService::Git => &self.git,
            ServeService::Arc => &self.arc,
            ServeService::Theme => &self.theme,
            ServeService::Ndb => &self.ndb,
            ServeService::Backup => &self.backup,
            ServeService::Fake => &self.fake,
            ServeService::Config => &self.config,
            ServeService::Mdview => &self.mdview,
            ServeService::Ral => &self.ral,
            ServeService::Ran => &self.ran,
            ServeService::Mycom => &self.mycom,
            ServeService::Calmath => &self.calmath,
            ServeService::Igcare => &self.igcare,
            ServeService::Deadlock => &self.deadlock,
            ServeService::Tutorial => &self.tutorial,
            ServeService::Network => &self.network,
            ServeService::Editor => &self.editor,
        }
    }

    pub fn for_service_mut(&mut self, svc: ServeService) -> &mut ServeServiceConfig {
        match svc {
            ServeService::Files => &mut self.files,
            ServeService::Http => &mut self.http_server,
            ServeService::Chess => &mut self.chess,
            ServeService::Xo => &mut self.xo,
            ServeService::Nsheet => &mut self.nsheet,
            ServeService::Ndoc => &mut self.ndoc,
            ServeService::Nppt => &mut self.nppt,
            ServeService::Git => &mut self.git,
            ServeService::Arc => &mut self.arc,
            ServeService::Theme => &mut self.theme,
            ServeService::Ndb => &mut self.ndb,
            ServeService::Backup => &mut self.backup,
            ServeService::Fake => &mut self.fake,
            ServeService::Config => &mut self.config,
            ServeService::Mdview => &mut self.mdview,
            ServeService::Ral => &mut self.ral,
            ServeService::Ran => &mut self.ran,
            ServeService::Mycom => &mut self.mycom,
            ServeService::Calmath => &mut self.calmath,
            ServeService::Igcare => &mut self.igcare,
            ServeService::Deadlock => &mut self.deadlock,
            ServeService::Tutorial => &mut self.tutorial,
            ServeService::Network => &mut self.network,
            ServeService::Editor => &mut self.editor,
        }
    }
}

pub(crate) mod globals;
pub(crate) use globals::{AliasStore, ConfigScope};

/// Test-only override for the global config file location.
///
/// Tests that write the global config point it at a temp file so the
/// developer's real `config.toml` is never touched.
///
/// The slot is thread-local on purpose: `config_path()` is read by `save()`,
/// so a process-global override let a *parallel* test's save land in this
/// test's temp file — which made "an unchanged config must not be rewritten"
/// observe a rewrite. With a per-thread slot every test only redirects its
/// own thread, and saves from other tests fall back to the shared test file.
#[cfg(test)]
thread_local! {
    static TEST_CONFIG_PATH: std::cell::RefCell<Option<PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// Test-only: redirect the global config file to `path` (`None` restores the
/// per-process temp file).
#[cfg(test)]
pub(crate) fn set_test_config_path(path: Option<PathBuf>) {
    TEST_CONFIG_PATH.with(|slot| *slot.borrow_mut() = path);
}

#[cfg(test)]
fn test_config_path() -> Option<PathBuf> {
    TEST_CONFIG_PATH.with(|slot| slot.borrow().clone())
}

/// Test-only: the config file every test writes to. It lives in the OS temp
/// directory, so no test run can modify the real `config.toml`.
#[cfg(test)]
pub(crate) fn test_config_file() -> PathBuf {
    std::env::temp_dir().join(format!("ntc-test-config-{}.toml", std::process::id()))
}
pub mod lang;

/// Global configuration (persisted to disk)
#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_output_path")]
    pub output_path: PathBuf,
    #[serde(default = "default_max_depth")]
    pub max_depth: usize,
    #[serde(default)]
    pub show_line_numbers: bool,
    #[serde(default = "default_num_threads")]
    pub num_threads: usize,
    /// Directories whose name should be ignored during tree/reports
    #[serde(default = "default_ignored_dirs")]
    pub ignored_directory_names: HashSet<String>,
    /// File extensions to ignore (even if otherwise supported)
    #[serde(default)]
    pub ignored_extensions: HashSet<String>,
    /// Extra extensions that should be treated as supported
    #[serde(default)]
    pub extra_supported_extensions: HashSet<String>,
    /// Specific filenames to ignore (e.g., "Cargo.lock")
    #[serde(default)]
    pub ignored_files: HashSet<String>,
    /// Specific filenames to always treat as supported
    #[serde(default)]
    pub extra_supported_files: HashSet<String>,
    /// Directory names/patterns that override the ignore lists globally.
    /// Unlike the local store, the global config keeps these as a separate
    /// layer so a care pattern can override a broader ignore pattern.
    #[serde(default, skip_serializing_if = "HashSet::is_empty")]
    pub cared_directory_names: HashSet<String>,
    /// Extension names/patterns that override the ignore lists globally.
    #[serde(default, skip_serializing_if = "HashSet::is_empty")]
    pub cared_extensions: HashSet<String>,
    /// File names/patterns that override the ignore lists globally.
    #[serde(default, skip_serializing_if = "HashSet::is_empty")]
    pub cared_files: HashSet<String>,
    /// Custom history file path (None = default location)
    #[serde(default)]
    pub history_path: Option<PathBuf>,
    /// Whether history saving is enabled
    #[serde(default = "default_history_enabled")]
    pub history_enabled: bool,
    /// Whether file watcher is enabled
    #[serde(default)]
    pub file_watcher_enabled: bool,

    /// Max change events shown in the watcher box before "… and N more".
    /// Set via `config watch limit <n>`.
    #[serde(default = "default_watch_limit")]
    pub watch_limit: usize,

    /// Whether color output is enabled
    #[serde(default = "default_color_enabled")]
    pub color_enabled: bool,

    /// Set once the automatic colour default has been migrated for this
    /// config file. Absent in configs written before the migration.
    #[serde(default)]
    pub color_auto_defaulted: bool,

    #[serde(default)]
    pub teleports: HashMap<String, PathBuf>,

    /// NTC-managed environment variables (`config env NAME value`).
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub env: HashMap<String, String>,

    #[serde(default)]
    pub run_aliases: HashMap<String, String>,

    /// `#param --hint-*` completion specs for run aliases, keyed by
    /// lowercased alias name (serialized `#x --hint-dir …` form).
    #[serde(default)]
    pub run_alias_hints: HashMap<String, String>,

    /// Named value lists for `#param --hint-n <name>` / `--select-n <name>`
    /// (managed with `ral hintn`), keyed by lowercased list name.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub run_hint_lists: HashMap<String, Vec<String>>,

    /// Saved read-only SQL queries for the `ndb` shell (`dbal` dimension:
    /// `qal` lives in the editor, `ral` in the ntc shell, `dbal` in ndb).
    #[serde(default)]
    pub db_aliases: HashMap<String, String>,

    /// `#param --hint-*` specs for `dbal` aliases (`ndb`), keyed by
    /// lowercased alias name. Includes `--hint-table` /
    /// `--hint-table-col-name`, which only `ndb` can resolve.
    #[serde(default)]
    pub db_alias_hints: HashMap<String, String>,

    #[serde(default)]
    pub math_functions: HashMap<String, String>,

    /// Set via `watch trigger <alias>` or `watch trigger off`.
    #[serde(default)]
    pub watch_trigger_alias: Option<String>,

    /// Saved `fake` generator groups for the `fake` shell command, keyed by
    /// lowercased group name; each value is an ordered list of columns.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub fake_groups: HashMap<String, Vec<FakeColumn>>,

    /// Whether autosuggest (ghost text) is enabled in the shell
    #[serde(default = "default_autosuggest_enabled")]
    pub autosuggest_enabled: bool,

    /// Whether an empty prompt shows a read-only teaching hint (idle mode)
    #[serde(default = "default_idle_hint_enabled")]
    pub idle_hint_enabled: bool,

    /// Whether git integration (prompt branch, browser symbols) is enabled
    #[serde(default = "default_git_integration_enabled")]
    pub git_integration_enabled: bool,

    /// Whether the shell prompt shows the `[YYYY-MM-DD HH:MM]` timestamp
    /// line. Set with `config datetime ON|OFF`; default ON.
    #[serde(default = "default_datetime_enabled")]
    pub datetime_enabled: bool,

    /// Prompt symbol selector: 1=>`>`, 2=>`$`, 3=>`%`, 4=>`#`, 5=>`:!`, 6=>`@`.
    /// Set with `config curzor_symbol <1-6>`; default 1.
    #[serde(default = "default_curzor_symbol")]
    pub curzor_symbol: u8,

    /// Print per-phase tree-render timings to stderr (`config debug ON`).
    #[serde(default)]
    pub debug_enabled: bool,

    /// Show the `Executing:` / completion / exit notices around external
    /// commands. Set with `config info ON|OFF`.
    #[serde(default = "default_exec_info_enabled")]
    pub exec_info_enabled: bool,

    /// Whether external-shell integration is enabled (installed shell names
    /// in the hinter, launcher-argument completion, and `ntc ps` mode).
    #[serde(default = "default_integration_shell_enabled")]
    pub integration_shell_enabled: bool,

    /// Whether curated programming tools/compilers (installed on `PATH`) join
    /// level-1 hints and get basic argument completion.
    #[serde(default = "default_code_tools_enabled")]
    pub code_tools_enabled: bool,

    /// QSC (Quick Short Command) global hotkey, if configured
    #[serde(default)]
    pub qsc: Option<QscHotkey>,

    /// Interface language (english, thai, chinese)
    #[serde(default = "default_language")]
    pub language: String,
    /// Whether the selected language is fully active
    #[serde(default = "default_language_active")]
    pub language_active: bool,

    /// Use ASCII-only icons (→+ etc) for pipe-safe/legacy terminal output
    #[serde(default)]
    pub ascii_fallback: bool,

    /// Full box-drawing UI mode set by `ui modern` (false = `ui normal`,
    /// the default simple ASCII UI)
    #[serde(default)]
    pub ui_modern: bool,

    /// OpenWeather API key used by the `tmprt weather` command
    #[serde(default)]
    pub openweather_api_key: Option<String>,

    /// Default city used by the `tmprt weather` command when none is given
    #[serde(default)]
    pub openweather_default_city: Option<String>,

    /// Whether directory tree view is shown in shell prompt
    #[serde(default = "default_dir_view_enabled")]
    pub dir_view_enabled: bool,

    /// Whether files are included in the automatic navigation tree
    #[serde(default)]
    pub file_view_enabled: bool,

    /// Whether `cd` / `tp` / `tpb` / `gos` clear the screen before printing
    /// the new tree. Set with `config auto_clear_screen ON|OFF` (alias `acs`).
    #[serde(default = "default_auto_clear_screen")]
    pub auto_clear_screen: bool,

    /// File format used by the `todo` command (`future_todo.<ext>`).
    /// One of: txt, md, json, toml, yaml, html.
    #[serde(default = "default_todo_format")]
    pub todo_format: String,

    /// Ranfile format `ran init` writes and `ran fmt` converted to last.
    /// One of: toml, json, yaml.
    #[serde(default = "default_ran_format")]
    pub ran_format: String,

    /// Whether file sizes are auto-calculated in the navigation tree
    #[serde(default)]
    pub auto_size_files: bool,

    /// Whether directory sizes are auto-calculated in the navigation tree
    #[serde(default)]
    pub auto_size_dirs: bool,

    /// Whether the daily new-release notice is shown at shell startup
    #[serde(default = "default_update_check_enabled")]
    pub update_check_enabled: bool,

    /// Whether the shell intro is shown at startup (ntc logo, ntpkg info,
    /// watcher info). Turn off with `config intro_view off`.
    #[serde(default = "default_intro_view_enabled")]
    pub intro_view_enabled: bool,

    /// Prefix for pasted screenshot PNGs (`image` -> `image_1.png`).
    /// Set with `config snip_name <prefix>`; only letters, digits, `-` and `_`
    /// are accepted.
    #[serde(default = "default_snip_name")]
    pub snip_name: String,

    /// Quiet, compact shell mode: no startup welcome/version, shorter tree
    /// tags and no idle teaching animation. Set with `mode hp`.
    #[serde(default)]
    pub high_performance_mode: bool,

    /// Default `nfe` preview pane layout: half, wide or full.
    /// Set with `config nfe layout <half|wide|full>`.
    #[serde(default = "default_nfe_layout")]
    pub nfe_layout: String,

    /// Default `nfe` image preview width in cells (16, 24, 32 or 48).
    #[serde(default = "default_nfe_thumb")]
    pub nfe_thumb: usize,

    /// Default `nfe` image preview density: auto, sextant or half.
    #[serde(default = "default_nfe_density")]
    pub nfe_density: String,

    /// Whether the nfe browser lists hidden files on startup.
    #[serde(default = "default_nfe_show_hidden")]
    pub nfe_show_hidden: bool,

    /// Default nfe sort column: name, size, date or type.
    #[serde(default = "default_nfe_sort")]
    pub nfe_sort: String,

    /// Per-service `serve` defaults (port + bind), see `ServeConfig`
    #[serde(default = "default_serve_config")]
    pub serve: ServeConfig,
}

// Single source of truth for alias name validation, used by config and
// command code alike. Reserved names come from the command registry so
// validation matches dispatch: any name the shell would resolve to a
// built-in (case-insensitively) is rejected, because alias expansion runs
// before dispatch and would otherwise shadow the command.
pub fn validate_alias_name(name: &str) -> bool {
    // Historically reserved names that are not built-in commands. They
    // fall through to system commands today; keeping them reserved stops
    // an alias from shadowing those.
    const EXTRA_RESERVED: &[&str] = &[
        "txt",
        "showcg",
        "diff",
        "python_activate",
        "python_deactivate",
        "python_showenv",
    ];

    if name.trim().is_empty() || name.contains(' ') {
        return false;
    }

    if name.contains('@') || name.contains('#') {
        return false;
    }

    if EXTRA_RESERVED.contains(&name) {
        return false;
    }

    // Keep the `plugin` namespace reserved in any case, matching dispatch's
    // case-insensitive lookup even if the built-in registry changes.
    // `is_reserved` below normally covers it as well.
    if name.eq_ignore_ascii_case("plugin") {
        return false;
    }

    // A trusted plugin may export this name directly. Alias expansion runs
    // before dispatch, so allowing the alias would silently shadow it.
    if crate::shell::commands::plugin::direct(name).is_some() {
        return false;
    }

    !crate::shell::commands::registry_data::registry().is_reserved(name)
}

fn default_output_path() -> PathBuf {
    dirs::desktop_dir().unwrap_or_else(|| PathBuf::from("."))
}
fn default_max_depth() -> usize {
    2
}
fn default_num_threads() -> usize {
    // Documented default for `config threads` (see docs/ntc_250_sd_and_sa.md).
    4
}
fn default_watch_limit() -> usize {
    10
}
fn default_history_enabled() -> bool {
    false
}
fn default_color_enabled() -> bool {
    // Modern terminals (Win10/11 conhost, Windows Terminal, macOS, Linux,
    // Termux) default to colour; legacy Win7/8 conhost defaults to plain.
    crate::utils::terminal::color_default()
}
fn default_autosuggest_enabled() -> bool {
    true
}

fn default_idle_hint_enabled() -> bool {
    true
}

fn default_git_integration_enabled() -> bool {
    false
}

fn default_datetime_enabled() -> bool {
    true
}

fn default_curzor_symbol() -> u8 {
    2
}

fn default_integration_shell_enabled() -> bool {
    false
}

fn default_code_tools_enabled() -> bool {
    false
}

pub const VALID_LANGUAGES: &[&str] = &["english", "thai", "lao", "chinese"];

fn default_language() -> String {
    "english".to_string()
}

fn default_language_active() -> bool {
    true
}

fn default_dir_view_enabled() -> bool {
    true
}

/// Command execution notices are on by default; `config info off` makes output
/// from external commands the only thing shown.
fn default_exec_info_enabled() -> bool {
    true
}

/// Navigation (`cd`, `tp`, `tpb`, `gos`) clears the screen by default, the way
/// it always has; `config acs off` keeps the scrollback instead.
fn default_auto_clear_screen() -> bool {
    true
}

pub const VALID_TODO_FORMATS: &[&str] = &["txt", "md", "json", "toml", "yaml", "html"];

fn default_todo_format() -> String {
    "md".to_string()
}

pub const VALID_RAN_FORMATS: &[&str] = &["toml", "json", "yaml"];

fn default_ran_format() -> String {
    "toml".to_string()
}

fn default_update_check_enabled() -> bool {
    true
}

fn default_intro_view_enabled() -> bool {
    true
}

pub const VALID_NFE_LAYOUTS: &[&str] = &["half", "wide", "full"];
/// Panel preview widths in cells; 0 fills the preview pane.
pub const NFE_THUMB_SIZES: &[usize] = &[0, 16, 24, 32, 48];
/// The same widths as the keys the CLI and config page use.
pub const NFE_THUMB_LABELS: &[&str] = &["fill", "16", "24", "32", "48"];
pub const VALID_NFE_DENSITIES: &[&str] = &["auto", "sextant", "half"];
pub const VALID_NFE_SORTS: &[&str] = &["name", "size", "date", "type"];

fn default_nfe_layout() -> String {
    "wide".to_string()
}

fn default_nfe_thumb() -> usize {
    // 0 = fill the pane: the preview gets the space it was given.
    0
}

/// Human label for a stored thumbnail width (`fill` / `32 cells`).
pub fn nfe_thumb_label(cols: usize) -> String {
    if cols == 0 {
        "fill".to_string()
    } else {
        format!("{} cells", cols)
    }
}

/// Machine key for a stored thumbnail width (`fill` / `32`).
pub fn nfe_thumb_key(cols: usize) -> String {
    if cols == 0 {
        "fill".to_string()
    } else {
        cols.to_string()
    }
}

fn default_nfe_density() -> String {
    "auto".to_string()
}

fn default_nfe_show_hidden() -> bool {
    true
}

fn default_nfe_sort() -> String {
    "name".to_string()
}

pub const DEFAULT_SNIP_NAME: &str = "image";

fn default_snip_name() -> String {
    DEFAULT_SNIP_NAME.to_string()
}

/// Every serve service binds to loopback by default; a service only becomes
/// reachable on the LAN when the user sets `--bind` explicitly.
fn default_serve_bind() -> String {
    "127.0.0.1".to_string()
}

/// Fallback for a service table that exists but omits `port`.
fn default_serve_port() -> u16 {
    5555
}

fn serve_config_at(port: u16) -> ServeServiceConfig {
    ServeServiceConfig {
        port,
        bind: default_serve_bind(),
    }
}

/// One constructor per service so each has its own default port. Ports are
/// distinct on purpose: two services (or two shells) can run side by side
/// without a bind conflict, and a config file predating a service table still
/// gets that service's own port through the serde defaults below.
macro_rules! serve_service_defaults {
    ($($fn_name:ident => $port:expr),* $(,)?) => {
        $(
            fn $fn_name() -> ServeServiceConfig {
                serve_config_at($port)
            }
        )*
    };
}

serve_service_defaults! {
    default_serve_files => 5555,
    default_serve_http => 5080,
    default_serve_chess => 38533,
    default_serve_xo => 38534,
    default_serve_nsheet => 38535,
    default_serve_ndoc => 38536,
    default_serve_nppt => 38537,
    default_serve_git => 7124,
    default_serve_arc => 10103,
    default_serve_theme => 24855,
    default_serve_ndb => 44200,
    default_serve_backup => 21315,
    default_serve_fake => 6115,
    default_serve_service_config => 34366,
    default_serve_mdview => 24149,
    default_serve_ral => 30132,
    default_serve_ran => 30134,
    default_serve_mycom => 27342,
    default_serve_calmath => 31239,
    default_serve_igcare => 9730,
    default_serve_deadlock => 44444,
    default_serve_tutorial => 12345,
    default_serve_network => 45559,
    default_serve_editor => 48765,
}

fn default_serve_config() -> ServeConfig {
    ServeConfig {
        files: default_serve_files(),
        http_server: default_serve_http(),
        chess: default_serve_chess(),
        xo: default_serve_xo(),
        nsheet: default_serve_nsheet(),
        ndoc: default_serve_ndoc(),
        nppt: default_serve_nppt(),
        git: default_serve_git(),
        arc: default_serve_arc(),
        theme: default_serve_theme(),
        ndb: default_serve_ndb(),
        backup: default_serve_backup(),
        fake: default_serve_fake(),
        config: default_serve_service_config(),
        mdview: default_serve_mdview(),
        ral: default_serve_ral(),
        ran: default_serve_ran(),
        mycom: default_serve_mycom(),
        calmath: default_serve_calmath(),
        igcare: default_serve_igcare(),
        deadlock: default_serve_deadlock(),
        tutorial: default_serve_tutorial(),
        network: default_serve_network(),
        editor: default_serve_editor(),
    }
}

fn default_ignored_dirs() -> HashSet<String> {
    let mut s = HashSet::new();
    s.insert("target".to_string());
    s.insert("build".to_string());
    s.insert("venv".to_string());
    s.insert("node_modules".to_string());
    s.insert("installer".to_string());
    s.insert("logs".to_string());
    s.insert(".git".to_string());
    s
}

/// Normalize one extension value or pattern: trim, strip a leading `*.` or
/// `.`, and lowercase. `log`, `.log`, `.LOG` and `*.log` all become `log`;
/// wildcard patterns such as `log*` or `*log` are preserved.
pub(crate) fn normalize_ext_value(raw: &str) -> String {
    let trimmed = raw.trim();
    let without_star_dot = trimmed.strip_prefix("*.").unwrap_or(trimmed);
    without_star_dot
        .strip_prefix('.')
        .unwrap_or(without_star_dot)
        .to_lowercase()
}

/// One lock for every test that touches process-global config state: the
/// singleton swap ([`Config::with_test_config`]) and the `config_path()`
/// redirect used by the config-file tests must never overlap, or a `save()`
/// from one test lands in another test's temp file.
#[cfg(test)]
fn config_test_lock() -> std::sync::MutexGuard<'static, ()> {
    static CONFIG_TEST_SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    CONFIG_TEST_SERIAL
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

impl Config {
    /// Validate a screenshot filename prefix: 1-32 ASCII letters, digits,
    /// `-` or `_`, with at least one letter or digit. Keeping the token inert
    /// prevents a config value from adding directories or extensions.
    pub fn normalize_snip_name(raw: &str) -> Option<String> {
        let name = raw.trim();
        if name.is_empty()
            || name.len() > 32
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            || !name.chars().any(|c| c.is_ascii_alphanumeric())
        {
            return None;
        }
        Some(name.to_string())
    }

    pub fn new() -> Self {
        Self {
            output_path: default_output_path(),
            max_depth: default_max_depth(),
            show_line_numbers: false,
            num_threads: default_num_threads(),
            ignored_directory_names: default_ignored_dirs(),
            ignored_extensions: HashSet::new(),
            extra_supported_extensions: HashSet::new(),
            ignored_files: HashSet::new(),
            extra_supported_files: HashSet::new(),
            cared_directory_names: HashSet::new(),
            cared_extensions: HashSet::new(),
            cared_files: HashSet::new(),
            history_path: None,
            history_enabled: default_history_enabled(),
            file_watcher_enabled: false,
            watch_limit: default_watch_limit(),
            color_enabled: default_color_enabled(),
            // A fresh config already uses the platform default, so no
            // one-time migration is needed.
            color_auto_defaulted: true,
            autosuggest_enabled: default_autosuggest_enabled(),
            idle_hint_enabled: default_idle_hint_enabled(),
            git_integration_enabled: default_git_integration_enabled(),
            datetime_enabled: default_datetime_enabled(),
            curzor_symbol: default_curzor_symbol(),
            debug_enabled: false,
            exec_info_enabled: default_exec_info_enabled(),
            integration_shell_enabled: default_integration_shell_enabled(),
            code_tools_enabled: default_code_tools_enabled(),
            teleports: HashMap::new(),
            env: HashMap::new(),
            run_aliases: HashMap::new(),
            run_alias_hints: HashMap::new(),
            run_hint_lists: HashMap::new(),
            db_aliases: HashMap::new(),
            db_alias_hints: HashMap::new(),
            math_functions: HashMap::new(),
            watch_trigger_alias: None,
            fake_groups: HashMap::new(),
            qsc: None,
            language: default_language(),
            language_active: default_language_active(),
            ascii_fallback: false,
            ui_modern: false,
            openweather_api_key: None,
            openweather_default_city: None,
            dir_view_enabled: default_dir_view_enabled(),
            file_view_enabled: false,
            auto_clear_screen: default_auto_clear_screen(),
            todo_format: default_todo_format(),
            ran_format: default_ran_format(),
            auto_size_files: false,
            auto_size_dirs: false,
            update_check_enabled: default_update_check_enabled(),
            intro_view_enabled: default_intro_view_enabled(),
            snip_name: default_snip_name(),
            high_performance_mode: false,
            nfe_layout: default_nfe_layout(),
            nfe_thumb: default_nfe_thumb(),
            nfe_density: default_nfe_density(),
            nfe_show_hidden: default_nfe_show_hidden(),
            nfe_sort: default_nfe_sort(),
            serve: default_serve_config(),
        }
    }

    // ---- Persistence ----
    fn config_path() -> Option<PathBuf> {
        #[cfg(test)]
        {
            // Tests never touch the developer's real `config.toml`: the path
            // points at a per-process temp file unless a test overrides it.
            Some(test_config_path().unwrap_or_else(test_config_file))
        }
        #[cfg(not(test))]
        {
            // Honor `NTC_CONFIG_HOME` (portable installs / spawned-binary
            // tests); the default is still the platform config directory.
            Some(
                crate::utils::paths::config_home()
                    .join("ntc")
                    .join("config.toml"),
            )
        }
    }

    /// Path of the global `config.toml`, for display in the browser GUIs.
    pub fn global_config_path() -> Option<PathBuf> {
        Self::config_path()
    }

    /// Move an unparseable config aside so ntc can start from defaults
    /// without destroying what the user wrote. Returns the preserved path.
    fn quarantine(path: &Path) -> Option<PathBuf> {
        let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let name = path.file_name()?.to_str()?;
        let kept =
            path.with_file_name(format!("{}.corrupt-{}-{}", name, stamp, std::process::id()));
        if fs::rename(path, &kept).is_ok() {
            return Some(kept);
        }
        // A rename can fail across filesystems or while another handle holds
        // the file on Windows; a copy still preserves the bytes.
        if fs::copy(path, &kept).is_ok() {
            let _ = fs::remove_file(path);
            return Some(kept);
        }
        None
    }

    /// Load config from disk, then merge .ntconfig if present in current dir
    pub fn load() -> Self {
        let mut loaded_from_file = false;
        let mut cfg = if let Some(path) = Self::config_path() {
            if path.exists() {
                loaded_from_file = true;
                match fs::read_to_string(&path) {
                    Ok(content) => {
                        match toml::from_str::<Self>(&content) {
                            Ok(c) => c,
                            Err(e) => {
                                // Keep the broken file instead of replacing it
                                // with defaults at exit: the user's settings
                                // (and every run alias) are still in there.
                                match Self::quarantine(&path) {
                                    Some(kept) => eprintln!(
                                        "Warning: config file '{}' has invalid TOML ({}). It was preserved as '{}'; ntc is using defaults.",
                                        path.display(),
                                        e,
                                        kept.display()
                                    ),
                                    None => eprintln!(
                                        "Warning: config file '{}' has invalid TOML ({}). Using defaults.",
                                        path.display(),
                                        e
                                    ),
                                }
                                Self::new()
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!(
                            "Warning: could not read config file '{}': {}. Using defaults.",
                            path.display(),
                            e
                        );
                        Self::new()
                    }
                }
            } else {
                Self::new()
            }
        } else {
            Self::new()
        };

        // One-time migration: older versions stored `color_enabled = false`
        // as the default, which left modern terminals colourless. Apply the
        // platform default once and persist the marker, so a deliberate
        // `setc OFF` afterwards sticks.
        let migrated =
            loaded_from_file && cfg.migrate_color_default(crate::utils::terminal::color_default());

        // Auto-detect terminal capabilities. Ensure VT was attempted first
        // (matters when the lib is used without main()'s init call).
        #[cfg(windows)]
        {
            crate::utils::terminal::init();
        }
        let caps = crate::utils::terminal::detect();

        // Auto-disable ANSI colors when VT is unavailable (Win7/8 legacy
        // conhost, Admin legacy conhost) or when NO_COLOR/TERM=dumb is set.
        // `detect()` already folds those into `caps.color`; `set_override`
        // makes `colored` strip codes, and `SHOULD_COLORIZE` gates the
        // raw-ANSI paths (logo, syntax highlight).
        let effective_color = cfg.color_enabled && caps.color;
        colored::control::set_override(effective_color);

        // Auto-enable ASCII fallback when piped or legacy terminal
        if !caps.is_terminal || !caps.color {
            cfg.ascii_fallback = true;
        }
        crate::utils::terminal::set_ascii_mode(cfg.ascii_fallback);
        crate::utils::terminal::set_ui_modern(cfg.ui_modern);

        // Load the language pack directly (no GLOBAL_CONFIG access — avoids deadlock
        // during LazyLock init of the global singleton)
        crate::utils::config::lang::set_map(crate::utils::config::lang::load(&cfg.language));

        // Local ntconfig.toml is NOT merged into global Config.
        // Local settings are read separately when needed (see `get_local_config()`
        // and the combined query helpers below). This keeps global and local
        // completely independent — deleting ntconfig.toml never affects global.

        crate::utils::performance::set_high_performance(cfg.high_performance_mode);

        if migrated {
            cfg.save();
        }
        cfg
    }

    /// Reload config from disk (global and local)
    pub fn reload() -> Self {
        Self::load()
    }

    /// Reload the global config singleton
    pub fn reload_global() {
        let new_config = Self::reload();
        let mut cfg = Self::write_global();
        *cfg = new_config;
    }

    /// Read the local ntconfig.toml from the current directory, if it exists.
    /// This is kept completely separate from the global Config — local settings
    /// are never written into the global struct.
    pub fn get_local_config() -> Option<LocalConfig> {
        if let Ok(cwd) = std::env::current_dir() {
            let local_path = cwd.join("ntconfig.toml");
            if local_path.exists() {
                if let Ok(content) = fs::read_to_string(&local_path) {
                    if let Ok(local) = toml::from_str::<LocalConfig>(&content) {
                        return Some(local);
                    }
                }
            }
        }
        None
    }

    /// Apply the one-time colour-default migration to a config loaded from an
    /// older file. Returns `true` when the marker was set and the caller
    /// should persist the config.
    fn migrate_color_default(&mut self, platform_default: bool) -> bool {
        if self.color_auto_defaulted {
            return false;
        }
        self.color_auto_defaulted = true;
        if platform_default {
            self.color_enabled = true;
        }
        true
    }

    /// Check if a directory name/pattern is ignored by the effective config.
    /// Care patterns win over ignore patterns.
    pub fn is_dir_ignored(name: &str) -> bool {
        Self::effective_igcare().dir_ignored(name)
    }

    /// Check if a file extension/pattern is ignored by the effective config.
    pub fn is_extension_ignored(ext: &str) -> bool {
        Self::effective_igcare().ext_ignored(ext)
    }

    /// Check if a filename/pattern is ignored by the effective config.
    pub fn is_file_ignored(name: &str) -> bool {
        Self::effective_igcare().file_ignored(name)
    }

    /// Effective ignore/care sets for the current directory.
    ///
    /// Precedence: the local config is applied on top of the global one, so a
    /// local "cared" name is never ignored (even when the global config
    /// ignores it) while every name the local config does not mention keeps
    /// the global behaviour. The global config file is never modified.
    ///
    /// Values are stored verbatim and may contain `*` / `?` globs; matching is
    /// performed by the `EffectiveIgcare` helpers below.
    pub fn effective_igcare() -> EffectiveIgcare {
        let cfg = Self::read_global();
        let mut eff = EffectiveIgcare {
            ignored_directory_names: cfg.ignored_directory_names.clone(),
            ignored_extensions: cfg
                .ignored_extensions
                .iter()
                .map(|e| normalize_ext_value(e))
                .collect(),
            extra_supported_extensions: cfg
                .extra_supported_extensions
                .iter()
                .map(|e| normalize_ext_value(e))
                .collect(),
            ignored_files: cfg.ignored_files.clone(),
            extra_supported_files: cfg.extra_supported_files.clone(),
            cared_directory_names: cfg.cared_directory_names.clone(),
            cared_extensions: cfg
                .cared_extensions
                .iter()
                .map(|e| normalize_ext_value(e))
                .collect(),
            cared_files: cfg.cared_files.clone(),
        };
        drop(cfg);

        if let Some(local) = Self::get_local_config() {
            if let Some(ref dirs) = local.ignored_directory_names {
                eff.ignored_directory_names.extend(dirs.iter().cloned());
            }
            if let Some(ref exts) = local.ignored_extensions {
                eff.ignored_extensions
                    .extend(exts.iter().map(|e| normalize_ext_value(e)));
            }
            if let Some(ref exts) = local.extra_supported_extensions {
                eff.extra_supported_extensions
                    .extend(exts.iter().map(|e| normalize_ext_value(e)));
            }
            if let Some(ref files) = local.ignored_files {
                eff.ignored_files.extend(files.iter().cloned());
            }
            if let Some(ref files) = local.extra_supported_files {
                eff.extra_supported_files.extend(files.iter().cloned());
            }
            if let Some(ref dirs) = local.cared_directory_names {
                eff.cared_directory_names.extend(dirs.iter().cloned());
            }
            if let Some(ref exts) = local.cared_extensions {
                eff.cared_extensions
                    .extend(exts.iter().map(|e| normalize_ext_value(e)));
            }
            if let Some(ref files) = local.cared_files {
                eff.cared_files.extend(files.iter().cloned());
            }
        }

        // Cared extensions/files are also treated as supported text formats,
        // and an exact cared value overrides an exact ignored value.
        eff.extra_supported_extensions
            .extend(eff.cared_extensions.iter().cloned());
        eff.extra_supported_files
            .extend(eff.cared_files.iter().cloned());
        for dir in eff.cared_directory_names.clone() {
            eff.ignored_directory_names.remove(&dir);
        }
        for ext in eff.cared_extensions.clone() {
            eff.ignored_extensions.remove(&ext);
        }
        for file in eff.cared_files.clone() {
            eff.ignored_files.remove(&file);
        }
        eff
    }

    /// Get the effective set of ignored directory names (global + local).
    pub fn get_ignored_dirs_combined() -> HashSet<String> {
        Self::effective_igcare().ignored_directory_names
    }

    /// Get the effective set of ignored extensions (global + local).
    pub fn get_ignored_extensions_combined() -> HashSet<String> {
        Self::effective_igcare().ignored_extensions
    }

    /// Get the effective set of ignored files (global + local).
    pub fn get_ignored_files_combined() -> HashSet<String> {
        Self::effective_igcare().ignored_files
    }

    /// Get the effective set of extra supported extensions (global + local).
    pub fn get_extra_supported_extensions_combined() -> HashSet<String> {
        Self::effective_igcare().extra_supported_extensions
    }

    /// Get the effective set of extra supported files (global + local).
    pub fn get_extra_supported_files_combined() -> HashSet<String> {
        Self::effective_igcare().extra_supported_files
    }

    /// Raw ignore/care sets of the global config (for the `igcared` listing).
    pub fn global_igcare_sets() -> IgcareSets {
        let cfg = Self::read_global();
        IgcareSets {
            ignored_directory_names: cfg.ignored_directory_names.clone(),
            ignored_extensions: cfg
                .ignored_extensions
                .iter()
                .map(|e| normalize_ext_value(e))
                .collect(),
            extra_supported_extensions: cfg
                .extra_supported_extensions
                .iter()
                .map(|e| normalize_ext_value(e))
                .collect(),
            ignored_files: cfg.ignored_files.clone(),
            extra_supported_files: cfg.extra_supported_files.clone(),
            cared_directory_names: cfg.cared_directory_names.clone(),
            cared_extensions: cfg
                .cared_extensions
                .iter()
                .map(|e| normalize_ext_value(e))
                .collect(),
            cared_files: cfg.cared_files.clone(),
        }
    }

    /// Raw ignore/care sets of the local `ntconfig.toml` (empty when there is
    /// no local config in the current directory).
    pub fn local_igcare_sets() -> IgcareSets {
        let mut sets = IgcareSets::default();
        let Some(local) = Self::get_local_config() else {
            return sets;
        };
        if let Some(v) = local.ignored_directory_names {
            sets.ignored_directory_names = v.into_iter().collect();
        }
        if let Some(v) = local.ignored_extensions {
            sets.ignored_extensions = v.into_iter().map(|e| normalize_ext_value(&e)).collect();
        }
        if let Some(v) = local.extra_supported_extensions {
            sets.extra_supported_extensions =
                v.into_iter().map(|e| normalize_ext_value(&e)).collect();
        }
        if let Some(v) = local.ignored_files {
            sets.ignored_files = v.into_iter().collect();
        }
        if let Some(v) = local.extra_supported_files {
            sets.extra_supported_files = v.into_iter().collect();
        }
        if let Some(v) = local.cared_directory_names {
            sets.cared_directory_names = v.into_iter().collect();
        }
        if let Some(v) = local.cared_extensions {
            sets.cared_extensions = v.into_iter().map(|e| normalize_ext_value(&e)).collect();
        }
        if let Some(v) = local.cared_files {
            sets.cared_files = v.into_iter().collect();
        }
        sets
    }

    // NOTE: merge_local() was removed. Local config is never merged into
    // global. Use get_local_config(), is_dir_ignored(), get_ignored_dirs_combined(),
    // etc. to check both global and local independently.

    /// Save this config instance to disk.
    /// Call only when you already hold a reference — do NOT re-acquire the
    /// global lock inside this method (that would deadlock if you hold a write
    /// lock on the same thread).
    ///
    /// The write is crash-safe and conservative:
    /// - the body is parsed back before it is written, so a serialization bug
    ///   can never leave an unreadable config;
    /// - an identical file is not rewritten, so read-only invocations (and the
    ///   exit-time `save_global`) do not open the truncation window at all;
    /// - a file that exists but cannot be parsed is moved aside rather than
    ///   overwritten with defaults.
    pub fn save(&self) {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                if let Err(e) = fs::create_dir_all(parent) {
                    eprintln!(
                        "Warning: failed to create config directory '{}': {}",
                        parent.display(),
                        e
                    );
                    return;
                }
            }
            let body = match toml::to_string_pretty(self) {
                Ok(toml) => toml,
                Err(e) => {
                    eprintln!("Warning: failed to serialize config: {}", e);
                    return;
                }
            };
            if toml::from_str::<Self>(&body).is_err() {
                eprintln!(
                    "Warning: refusing to write a config that does not round-trip; '{}' left untouched.",
                    path.display()
                );
                return;
            }
            if let Ok(current) = fs::read_to_string(&path) {
                if current == body {
                    return;
                }
                if !current.trim().is_empty() && toml::from_str::<Self>(&current).is_err() {
                    match Self::quarantine(&path) {
                        Some(kept) => eprintln!(
                            "Warning: config file '{}' could not be parsed; preserved as '{}'.",
                            path.display(),
                            kept.display()
                        ),
                        None => eprintln!(
                            "Warning: config file '{}' could not be parsed; writing the current settings over it.",
                            path.display()
                        ),
                    }
                }
            }
            if let Err(e) = crate::utils::atomic_write::write_atomic_str(&path, &body) {
                eprintln!(
                    "Warning: failed to write config to '{}': {}",
                    path.display(),
                    e
                );
            }
        }
    }

    // ---- History path resolution ----
    pub fn resolve_history_path(&self) -> Option<PathBuf> {
        if !self.history_enabled {
            return None;
        }
        if let Some(ref custom) = self.history_path {
            Some(custom.clone())
        } else {
            Some(
                std::env::current_dir()
                    .unwrap_or_else(|_| PathBuf::from("."))
                    .join("ntc_history.txt"),
            )
        }
    }

    // ---- Global singleton ----
    pub fn global() -> &'static RwLock<Config> {
        static CONFIG: std::sync::LazyLock<RwLock<Config>> =
            std::sync::LazyLock::new(|| RwLock::new(Config::load()));
        &CONFIG
    }

    /// Acquire a read lock, recovering from poison if a previous write panicked.
    pub(crate) fn read_global() -> std::sync::RwLockReadGuard<'static, Config> {
        Self::global().read().unwrap_or_else(|e| e.into_inner())
    }

    /// Acquire a write lock, recovering from poison if a previous write panicked.
    pub(crate) fn write_global() -> std::sync::RwLockWriteGuard<'static, Config> {
        Self::global().write().unwrap_or_else(|e| e.into_inner())
    }

    /// Save the global config by acquiring a **read** lock (safe to call from
    /// outside a write-lock section).
    pub fn save_global() {
        Self::read_global().save();
    }

    /// Replace the global config singleton with a custom instance.
    /// Useful for testing or early initialization.
    pub fn set_global(config: Config) {
        let high_performance = config.high_performance_mode;
        *Self::global().write().unwrap() = config;
        crate::utils::performance::set_high_performance(high_performance);
    }

    /// Temporarily inject a custom config, run `f`, then restore the original.
    /// Returns the result of `f`.
    ///
    /// # Example
    /// ```ignore
    /// let result = Config::with_test_config(custom_cfg, || {
    ///     // code that reads Config::global_get_*()
    /// });
    /// ```
    pub fn with_test_config<R>(config: Config, f: impl FnOnce() -> R) -> R {
        // Serialize whole swap-run-restore: without this, two parallel
        // tests each swap the singleton and observe each other's config
        // (flaky CI failures). The guard is held across `f()`.
        //
        // The same lock guards `with_temp_config`, which redirects
        // `config_path()`: a `save()` from inside `f()` must never land in
        // another test's temp file (that made the "unchanged save is not
        // rewritten" test see a rewritten file). Unit tests only — the
        // helper is compiled under `cfg(test)`.
        #[cfg(test)]
        let _serial = config_test_lock();
        let new_hp = config.high_performance_mode;
        let mut guard = Self::global().write().unwrap_or_else(|e| e.into_inner());
        let old = std::mem::replace(&mut *guard, config);
        let old_hp = old.high_performance_mode;
        crate::utils::performance::set_high_performance(new_hp);
        drop(guard);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        *Self::global().write().unwrap_or_else(|e| e.into_inner()) = old;
        crate::utils::performance::set_high_performance(old_hp);
        match result {
            Ok(v) => v,
            Err(e) => std::panic::resume_unwind(e),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

/// Local config file (ntconfig.toml) - ONLY ignore/care, run_aliases and db_aliases
/// All other settings are always global
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct LocalConfig {
    pub ignored_directory_names: Option<Vec<String>>,
    pub ignored_extensions: Option<Vec<String>>,
    pub extra_supported_extensions: Option<Vec<String>>,
    pub ignored_files: Option<Vec<String>>,
    pub extra_supported_files: Option<Vec<String>>,
    /// Names the local config explicitly *cares* about: they are never
    /// ignored, even when the global config ignores them. The global config
    /// itself is never modified — the local list only wins for this folder.
    pub cared_directory_names: Option<Vec<String>>,
    pub cared_extensions: Option<Vec<String>>,
    pub cared_files: Option<Vec<String>>,
    pub run_aliases: Option<HashMap<String, String>>,
    pub run_alias_hints: Option<HashMap<String, String>>,
    pub run_hint_lists: Option<HashMap<String, Vec<String>>>,
    pub db_aliases: Option<HashMap<String, String>>,
    pub db_alias_hints: Option<HashMap<String, String>>,
    pub fake_groups: Option<HashMap<String, Vec<FakeColumn>>>,
    /// Project-scoped NTC environment variables (`config env NAME value`).
    pub env: Option<HashMap<String, String>>,
}

/// One of the eight ignore/care lists a store can hold, named the way the web
/// dashboard and its JSON API spell it (`ignored_dirs`, `cared_exts`, …).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IgcareList {
    IgnoredDirs,
    IgnoredExts,
    IgnoredFiles,
    CaredDirs,
    CaredExts,
    CaredFiles,
    SupportedExts,
    SupportedFiles,
}

impl IgcareList {
    /// Parse the API name of a list (`ignored_dirs` and `ignored_directory_names`
    /// both work, so hand-written requests can use the config field names).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_lowercase().as_str() {
            "ignored_dirs" | "ignored_directory_names" => Some(IgcareList::IgnoredDirs),
            "ignored_exts" | "ignored_extensions" => Some(IgcareList::IgnoredExts),
            "ignored_files" => Some(IgcareList::IgnoredFiles),
            "cared_dirs" | "cared_directory_names" => Some(IgcareList::CaredDirs),
            "cared_exts" | "cared_extensions" => Some(IgcareList::CaredExts),
            "cared_files" => Some(IgcareList::CaredFiles),
            "supported_exts" | "extra_supported_extensions" => Some(IgcareList::SupportedExts),
            "supported_files" | "extra_supported_files" => Some(IgcareList::SupportedFiles),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            IgcareList::IgnoredDirs => "ignored_dirs",
            IgcareList::IgnoredExts => "ignored_exts",
            IgcareList::IgnoredFiles => "ignored_files",
            IgcareList::CaredDirs => "cared_dirs",
            IgcareList::CaredExts => "cared_exts",
            IgcareList::CaredFiles => "cared_files",
            IgcareList::SupportedExts => "supported_exts",
            IgcareList::SupportedFiles => "supported_files",
        }
    }

    /// True for the extension lists, which store bare extensions (`log`, not
    /// `.log`) the same way `ignore ext` does.
    pub fn is_ext(self) -> bool {
        matches!(
            self,
            IgcareList::IgnoredExts | IgcareList::CaredExts | IgcareList::SupportedExts
        )
    }
}

/// Raw ignore/care sets of one config store (global or local), used by the
/// `igcared` listing to show each source separately.
#[derive(Debug, Clone, Default)]
pub struct IgcareSets {
    pub ignored_directory_names: HashSet<String>,
    pub ignored_extensions: HashSet<String>,
    pub extra_supported_extensions: HashSet<String>,
    pub ignored_files: HashSet<String>,
    pub extra_supported_files: HashSet<String>,
    /// Only the local store has "cared" lists (un-ignore overrides).
    pub cared_directory_names: HashSet<String>,
    pub cared_extensions: HashSet<String>,
    pub cared_files: HashSet<String>,
}

impl IgcareSets {
    /// Render this store as a `.ntc.igcare` document — the same headings and
    /// field order `igcare import` reads and `igcare export` writes.
    pub fn to_export_toml(&self) -> String {
        let mut out = String::from(
            "# ntc ignore/care settings export\n# Import with: igcare import <file>\n\n",
        );
        for (name, set) in [
            ("ignored_directory_names", &self.ignored_directory_names),
            ("ignored_extensions", &self.ignored_extensions),
            (
                "extra_supported_extensions",
                &self.extra_supported_extensions,
            ),
            ("ignored_files", &self.ignored_files),
            ("extra_supported_files", &self.extra_supported_files),
            ("cared_directory_names", &self.cared_directory_names),
            ("cared_extensions", &self.cared_extensions),
            ("cared_files", &self.cared_files),
        ] {
            out.push_str(&format!("{} = {}\n\n", name, export_set(set)));
        }
        out
    }

    /// The effective (global + local) view of this directory, used by the
    /// `combined` export.
    pub fn from_effective(eff: &EffectiveIgcare) -> Self {
        IgcareSets {
            ignored_directory_names: eff.ignored_directory_names.clone(),
            ignored_extensions: eff.ignored_extensions.clone(),
            extra_supported_extensions: eff.extra_supported_extensions.clone(),
            ignored_files: eff.ignored_files.clone(),
            extra_supported_files: eff.extra_supported_files.clone(),
            cared_directory_names: eff.cared_directory_names.clone(),
            cared_extensions: eff.cared_extensions.clone(),
            cared_files: eff.cared_files.clone(),
        }
    }
}

/// Render one set as a TOML array, sorted, one item per line.
fn export_set(items: &HashSet<String>) -> String {
    if items.is_empty() {
        return "[]".to_string();
    }
    let mut sorted: Vec<&String> = items.iter().collect();
    sorted.sort();
    let mut out = String::from("[\n");
    for item in sorted {
        out.push_str(&format!("    {:?},\n", item));
    }
    out.push(']');
    out
}

/// Effective ignore/care sets for the current directory: the global sets with
/// the local sets applied on top (local "cared" names win over every ignore).
#[derive(Debug, Clone, Default)]
pub struct EffectiveIgcare {
    pub ignored_directory_names: HashSet<String>,
    pub ignored_extensions: HashSet<String>,
    pub extra_supported_extensions: HashSet<String>,
    pub ignored_files: HashSet<String>,
    pub extra_supported_files: HashSet<String>,
    /// Values that override the ignore lists, including both global and local
    /// care entries. Care always wins over ignore.
    pub cared_directory_names: HashSet<String>,
    pub cared_extensions: HashSet<String>,
    pub cared_files: HashSet<String>,
}

impl EffectiveIgcare {
    /// True when a directory name/pattern is hidden by the ignore lists.
    pub fn dir_ignored(&self, name: &str) -> bool {
        if crate::utils::pattern::matches_any(&self.cared_directory_names, name) {
            return false;
        }
        crate::utils::pattern::matches_any(&self.ignored_directory_names, name)
    }

    /// True when a file extension/pattern is hidden by the ignore lists.
    pub fn ext_ignored(&self, ext: &str) -> bool {
        let ext = normalize_ext_value(ext);
        if self.ext_extra_supported(&ext) {
            return false;
        }
        crate::utils::pattern::matches_any(&self.ignored_extensions, &ext)
    }

    /// True when a filename/pattern is hidden by the ignore lists.
    pub fn file_ignored(&self, name: &str) -> bool {
        if self.file_extra_supported(name) {
            return false;
        }
        crate::utils::pattern::matches_any(&self.ignored_files, name)
    }

    /// True when an extension is explicitly treated as a supported format.
    pub fn ext_extra_supported(&self, ext: &str) -> bool {
        let ext = normalize_ext_value(ext);
        crate::utils::pattern::matches_any(&self.cared_extensions, &ext)
            || crate::utils::pattern::matches_any(&self.extra_supported_extensions, &ext)
    }

    /// True when a filename is explicitly treated as a supported format.
    pub fn file_extra_supported(&self, name: &str) -> bool {
        crate::utils::pattern::matches_any(&self.cared_files, name)
            || crate::utils::pattern::matches_any(&self.extra_supported_files, name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_alias_name_rejects_reserved() {
        for cmd in [
            "god", "cd", "help", "exit", "quit", "run", "r", "ral", "math", "config", "diff",
            "backup", "view", "txt",
        ] {
            assert!(
                !validate_alias_name(cmd),
                "reserved '{}' should be rejected",
                cmd
            );
        }
    }

    #[test]
    fn test_validate_alias_name_rejects_at_hash() {
        assert!(!validate_alias_name("@foo"));
        assert!(!validate_alias_name("#bar"));
    }

    #[test]
    fn test_validate_alias_name_accepts_custom() {
        assert!(validate_alias_name("myalias"));
        assert!(validate_alias_name("build_project"));
        assert!(validate_alias_name("x"));
    }

    #[test]
    fn test_validate_alias_name_accepts_uppercase() {
        assert!(
            validate_alias_name("GO"),
            "uppercase 'GO' is not in reserved list"
        );
        assert!(
            validate_alias_name("DINO"),
            "uppercase 'DINO' is not in reserved list"
        );
    }

    #[test]
    fn test_validate_alias_name_matches_dispatch() {
        let registry = crate::shell::commands::registry_data::registry();
        for name in registry.names() {
            assert!(
                !validate_alias_name(name),
                "built-in '{name}' must be reserved"
            );
            assert!(
                !validate_alias_name(&name.to_uppercase()),
                "dispatch is case-insensitive, so '{name}' must be reserved in any case"
            );
        }
        // Names the old hand-maintained list missed: expansion runs before
        // dispatch, so these aliases would have shadowed real commands.
        for name in ["theme", "ping", "http", "skill", "sort", "time", "wi"] {
            assert!(!validate_alias_name(name), "'{name}' must be reserved");
        }
        // Historically reserved non-builtins stay reserved.
        for name in [
            "txt",
            "showcg",
            "diff",
            "python_activate",
            "python_deactivate",
            "python_showenv",
        ] {
            assert!(!validate_alias_name(name), "'{name}' must stay reserved");
        }
        // The 2.5.3 plugin namespace is reserved before the command exists,
        // in any case, so an alias can never shadow it.
        for name in ["plugin", "PLUGIN", "Plugin"] {
            assert!(!validate_alias_name(name), "'{name}' must be reserved");
        }
    }

    #[test]
    fn test_config_default_values() {
        let cfg = Config::new();
        assert_eq!(cfg.max_depth, 2);
        assert_eq!(cfg.num_threads, 4);
        assert!(!cfg.show_line_numbers);
        // Colour now follows the terminal: on for modern hosts, off for
        // legacy Win7/8 conhost.
        assert_eq!(cfg.color_enabled, crate::utils::terminal::color_default());
        assert!(!cfg.history_enabled);
        assert!(!cfg.file_watcher_enabled);
        assert_eq!(cfg.watch_limit, 10);
        assert!(cfg.teleports.is_empty());
        assert!(cfg.run_aliases.is_empty());
        assert!(cfg.db_aliases.is_empty());
        assert!(cfg.ignored_directory_names.contains("target"));
        assert!(cfg.ignored_directory_names.contains(".git"));
        assert!(cfg.ignored_directory_names.contains("node_modules"));
        assert!(!cfg.file_view_enabled);
        assert!(!cfg.auto_size_files);
        assert!(!cfg.auto_size_dirs);
        assert_eq!(cfg.snip_name, DEFAULT_SNIP_NAME);
    }

    #[test]
    fn legacy_color_off_migrates_to_platform_default_once() {
        let mut cfg: Config = toml::from_str("color_enabled = false\n").unwrap();
        assert!(!cfg.color_auto_defaulted);

        assert!(cfg.migrate_color_default(true));
        assert!(cfg.color_enabled);
        assert!(cfg.color_auto_defaulted);

        // The marker makes it a one-time change.
        assert!(!cfg.migrate_color_default(true));
        assert!(cfg.color_enabled);
    }

    #[test]
    fn legacy_color_stays_off_on_legacy_terminals() {
        // Legacy Win7/8 conhost still defaults to plain.
        let mut cfg: Config = toml::from_str("color_enabled = false\n").unwrap();
        assert!(cfg.migrate_color_default(false));
        assert!(!cfg.color_enabled);
        assert!(cfg.color_auto_defaulted);
    }

    #[test]
    fn explicit_off_after_migration_sticks() {
        let mut cfg: Config =
            toml::from_str("color_enabled = false\ncolor_auto_defaulted = true\n").unwrap();
        assert!(!cfg.migrate_color_default(true));
        assert!(!cfg.color_enabled);
    }

    #[test]
    fn test_normalize_snip_name() {
        assert_eq!(Config::normalize_snip_name("ntcpng"), Some("ntcpng".into()));
        assert_eq!(
            Config::normalize_snip_name("team-shot_2"),
            Some("team-shot_2".into())
        );
        for bad in ["", "  ", "../evil", "a/b", "a.b", "-", "_", &"x".repeat(33)] {
            assert_eq!(Config::normalize_snip_name(bad), None, "{bad:?} accepted");
        }
    }

    #[test]
    fn test_parse_on_off() {
        assert_eq!(Config::parse_on_off("ON"), Some(true));
        assert_eq!(Config::parse_on_off("on"), Some(true));
        assert_eq!(Config::parse_on_off("On"), Some(true));
        assert_eq!(Config::parse_on_off("OFF"), Some(false));
        assert_eq!(Config::parse_on_off("off"), Some(false));
        assert_eq!(Config::parse_on_off(""), None);
        assert_eq!(Config::parse_on_off("invalid"), None);
    }

    #[test]
    fn test_parse_num_threads() {
        assert_eq!(Config::parse_num_threads("4"), Some(4));
        assert_eq!(Config::parse_num_threads("1"), Some(1));
        assert_eq!(Config::parse_num_threads("0"), None);
        assert_eq!(Config::parse_num_threads("-1"), None);
        assert_eq!(Config::parse_num_threads("abc"), None);
    }

    #[test]
    fn test_serve_service_parse() {
        assert_eq!(ServeService::parse("files"), Some(ServeService::Files));
        assert_eq!(ServeService::parse("FILES"), Some(ServeService::Files));
        assert_eq!(ServeService::parse("http-server"), Some(ServeService::Http));
        assert_eq!(ServeService::parse("http"), Some(ServeService::Http));
        assert_eq!(ServeService::parse("chess"), Some(ServeService::Chess));
        assert_eq!(ServeService::parse("CHESS"), Some(ServeService::Chess));
        assert_eq!(ServeService::parse("theme"), Some(ServeService::Theme));
        assert_eq!(ServeService::parse("THEME"), Some(ServeService::Theme));
        assert_eq!(ServeService::parse("ndb"), Some(ServeService::Ndb));
        assert_eq!(ServeService::parse("NDB"), Some(ServeService::Ndb));
        assert_eq!(ServeService::parse("backup"), Some(ServeService::Backup));
        assert_eq!(ServeService::parse("BACKUP"), Some(ServeService::Backup));
        assert_eq!(ServeService::parse("fake"), Some(ServeService::Fake));
        assert_eq!(ServeService::parse("FAKE"), Some(ServeService::Fake));
        assert_eq!(ServeService::parse("config"), Some(ServeService::Config));
        assert_eq!(ServeService::parse("ral"), Some(ServeService::Ral));
        assert_eq!(ServeService::parse("RAN"), Some(ServeService::Ran));
        assert_eq!(ServeService::parse("ndoc"), Some(ServeService::Ndoc));
        assert_eq!(ServeService::parse("NDOC"), Some(ServeService::Ndoc));
        assert_eq!(ServeService::parse("nppt"), Some(ServeService::Nppt));
        assert_eq!(ServeService::parse("NPPT"), Some(ServeService::Nppt));
        assert_eq!(ServeService::parse("nope"), None);
        assert_eq!(ServeService::parse(""), None);
        assert_eq!(ServeService::Files.name(), "files");
        assert_eq!(ServeService::Http.name(), "http-server");
        assert_eq!(ServeService::Chess.name(), "chess");
        assert_eq!(ServeService::Theme.name(), "theme");
        assert_eq!(ServeService::Ndb.name(), "ndb");
        assert_eq!(ServeService::Backup.name(), "backup");
        assert_eq!(ServeService::Fake.name(), "fake");
        assert_eq!(ServeService::Config.name(), "config");
        assert_eq!(ServeService::Ral.name(), "ral");
        assert_eq!(ServeService::Ran.name(), "ran");
        assert_eq!(ServeService::Ndoc.name(), "ndoc");
        assert_eq!(ServeService::Nppt.name(), "nppt");
    }

    #[test]
    fn test_serve_defaults() {
        let cfg = Config::new();
        // Every service is loopback-only by default and owns a distinct port.
        let expected = [
            (ServeService::Files, 5555),
            (ServeService::Http, 5080),
            (ServeService::Chess, 38533),
            (ServeService::Xo, 38534),
            (ServeService::Nsheet, 38535),
            (ServeService::Ndoc, 38536),
            (ServeService::Nppt, 38537),
            (ServeService::Git, 7124),
            (ServeService::Arc, 10103),
            (ServeService::Theme, 24855),
            (ServeService::Ndb, 44200),
            (ServeService::Backup, 21315),
            (ServeService::Fake, 6115),
            (ServeService::Config, 34366),
            (ServeService::Mdview, 24149),
            (ServeService::Ral, 30132),
            (ServeService::Ran, 30134),
            (ServeService::Mycom, 27342),
            (ServeService::Calmath, 31239),
            (ServeService::Igcare, 9730),
            (ServeService::Deadlock, 44444),
            (ServeService::Tutorial, 12345),
            (ServeService::Network, 45559),
            (ServeService::Editor, 48765),
        ];
        for (svc, port) in expected {
            let row = cfg.serve.for_service(svc);
            assert_eq!(row.port, port, "{} default port", svc.name());
            assert_eq!(row.bind, "127.0.0.1", "{} default bind", svc.name());
        }
        // Distinct ports: no two services collide on a fresh install.
        let mut ports: Vec<u16> = expected.iter().map(|(_, p)| *p).collect();
        ports.sort_unstable();
        let unique = ports.len();
        ports.dedup();
        assert_eq!(ports.len(), unique, "default ports must be unique");
    }

    #[test]
    #[test]
    fn curzor_symbol_maps_and_defaults_to_prompt() {
        assert_eq!(Config::curzor_symbol_char(1), Some(">"));
        assert_eq!(Config::curzor_symbol_char(2), Some("$"));
        assert_eq!(Config::curzor_symbol_char(3), Some("%"));
        assert_eq!(Config::curzor_symbol_char(4), Some("#"));
        assert_eq!(Config::curzor_symbol_char(5), Some(":!"));
        assert_eq!(Config::curzor_symbol_char(6), Some("@"));
        assert_eq!(Config::curzor_symbol_char(0), None);
        assert_eq!(Config::curzor_symbol_char(7), None);
        let cfg = Config::new();
        assert_eq!(cfg.curzor_symbol, 1);
        assert_eq!(Config::curzor_symbol_char(cfg.curzor_symbol), Some(">"));
    }

    #[test]
    fn high_performance_suppresses_git_and_datetime_without_editing_config() {
        let mut cfg = Config::new();
        cfg.git_integration_enabled = true;
        cfg.datetime_enabled = true;
        cfg.high_performance_mode = true;
        Config::with_test_config(cfg, || {
            assert!(!Config::global_get_git_integration_enabled());
            assert!(!Config::global_get_datetime_enabled());
        });
        let mut cfg2 = Config::new();
        cfg2.git_integration_enabled = true;
        cfg2.datetime_enabled = true;
        Config::with_test_config(cfg2, || {
            assert!(Config::global_get_git_integration_enabled());
            assert!(Config::global_get_datetime_enabled());
        });
    }

    fn test_high_performance_mode_defaults_off_and_round_trips() {
        let cfg: Config = toml::from_str("max_depth = 3\n").unwrap();
        assert!(!cfg.high_performance_mode);

        let mut cfg = Config::new();
        cfg.high_performance_mode = true;
        let encoded = toml::to_string(&cfg).unwrap();
        let decoded: Config = toml::from_str(&encoded).unwrap();
        assert!(decoded.high_performance_mode);
    }

    #[test]
    fn test_serve_serde_missing_table_falls_back_to_defaults() {
        // Old config.toml files have no [serve] table at all.
        let cfg: Config = toml::from_str("max_depth = 3\n").unwrap();
        assert_eq!(cfg.max_depth, 3);
        assert_eq!(cfg.serve.files.port, 5555);
        assert_eq!(cfg.serve.http_server.port, 5080);
        assert_eq!(cfg.serve.http_server.bind, "127.0.0.1");
        assert_eq!(cfg.serve.ndb.port, 44200);
        assert_eq!(cfg.serve.ndb.bind, "127.0.0.1");
    }

    #[test]
    fn test_serve_serde_roundtrip_preserves_values() {
        let mut cfg = Config::new();
        cfg.serve.files.port = 9000;
        cfg.serve.http_server.bind = "127.0.0.1".to_string();
        let s = toml::to_string(&cfg).unwrap();
        let back: Config = toml::from_str(&s).unwrap();
        assert_eq!(back.serve.files.port, 9000);
        assert_eq!(back.serve.http_server.bind, "127.0.0.1");
        assert_eq!(back.serve.http_server.port, 5080);
    }

    static CONFIG_TEST_TMP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    /// Point `Config::config_path()` at a fresh temp file for one test, then
    /// restore the per-process default. Serialized: the redirect is global.
    fn with_temp_config<R>(f: impl FnOnce(&Path) -> R) -> R {
        let _serial = config_test_lock();
        let seq = CONFIG_TEST_TMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("ntc-config-test-{}-{}", std::process::id(), seq));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        set_test_config_path(Some(path.clone()));
        let out = f(&path);
        set_test_config_path(None);
        let _ = fs::remove_dir_all(&dir);
        out
    }

    #[test]
    fn save_round_trips_and_skips_an_unchanged_rewrite() {
        with_temp_config(|path| {
            let mut cfg = Config::new();
            cfg.max_depth = 7;
            cfg.save();
            let text = fs::read_to_string(path).unwrap();
            let back: Config = toml::from_str(&text).unwrap();
            assert_eq!(back.max_depth, 7);

            let before = fs::metadata(path).unwrap().modified().unwrap();
            std::thread::sleep(std::time::Duration::from_millis(1100));
            cfg.save();
            let after = fs::metadata(path).unwrap().modified().unwrap();
            assert_eq!(before, after, "an unchanged config must not be rewritten");
        });
    }

    #[test]
    fn save_quarantines_an_unparseable_file_instead_of_overwriting_it() {
        with_temp_config(|path| {
            let broken = "max_depth = = 3\n";
            fs::write(path, broken).unwrap();
            Config::new().save();

            let text = fs::read_to_string(path).unwrap();
            assert!(toml::from_str::<Config>(&text).is_ok(), "{text}");
            let kept = fs::read_dir(path.parent().unwrap())
                .unwrap()
                .flatten()
                .map(|entry| entry.path())
                .find(|p| {
                    p.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .contains(".corrupt-")
                })
                .expect("broken config preserved");
            assert_eq!(fs::read_to_string(kept).unwrap(), broken);
        });
    }

    #[test]
    fn test_serve_getters_read_swapped_config() {
        let mut cfg = Config::new();
        cfg.serve.files.port = 9000;
        cfg.serve.http_server.bind = "127.0.0.1".to_string();
        Config::with_test_config(cfg, || {
            assert_eq!(Config::global_get_serve_port(ServeService::Files), 9000);
            assert_eq!(
                Config::global_get_serve_bind(ServeService::Http),
                "127.0.0.1"
            );
            assert_eq!(Config::global_get_serve_port(ServeService::Http), 5080);
        });
    }
}
