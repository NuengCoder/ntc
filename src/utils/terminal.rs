use std::io::IsTerminal;
use std::sync::atomic::{AtomicBool, Ordering};

/// Global flag set by config::load() — theme.rs reads it to pick ASCII icons.
static ASCII_MODE: AtomicBool = AtomicBool::new(false);

/// Whether `ui modern` is active: keeps the full box-drawing characters.
/// When false (`ui normal`, the default), non-ASCII UI characters are
/// converted to simple ASCII equivalents (tree connectors, box borders,
/// arrows, spinner).
static UI_MODERN: AtomicBool = AtomicBool::new(false);

/// Cached result of the Windows VT-enablement attempt.
/// `None` (false + NOT_INITIALIZED) means `init()` was never called;
/// callers should treat that as "unknown, try init first".
/// Windows-only: non-Windows `vt_enabled()`/`init()` early-return `true`,
/// so these would be dead code (and warnings) on Linux/Android/macOS builds.
#[cfg(windows)]
static VT_ENABLED: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static VT_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Set the ASCII-fallback mode (called by config during startup).
pub fn set_ascii_mode(enabled: bool) {
    ASCII_MODE.store(enabled, Ordering::Relaxed);
}

/// Whether ASCII-only output should be used (icons, box-drawing, etc).
pub fn is_ascii_mode() -> bool {
    ASCII_MODE.load(Ordering::Relaxed)
}

/// Set the `ui modern` mode (called by `ui` command and config load).
pub fn set_ui_modern(enabled: bool) {
    UI_MODERN.store(enabled, Ordering::Relaxed);
}

/// Whether `ui modern` mode is active.
pub fn is_ui_modern() -> bool {
    UI_MODERN.load(Ordering::Relaxed)
}

/// Whether UI output should use the simple ASCII character set.
/// `ui normal` (the default) is simple ASCII; `ui modern` uses the full
/// box-drawing characters. The explicit UI mode wins over the automatic
/// ASCII fallback so `ui modern` works even when the terminal reports no
/// colour or non-TTY stdout.
pub fn use_ascii_ui() -> bool {
    !is_ui_modern()
}

/// Whether VT processing is available for color output.
///
/// On non-Windows this is always true (Unix terminals handle ANSI natively).
/// On Windows it reflects the result of `init()`: true when
/// `ENABLE_VIRTUAL_TERMINAL_PROCESSING` could be enabled (or stdout is not
/// a console, e.g. piped — in which case codes are harmless and usually
/// stripped downstream).
pub fn vt_enabled() -> bool {
    #[cfg(not(windows))]
    {
        true
    }
    #[cfg(windows)]
    {
        if VT_INITIALIZED.load(Ordering::Relaxed) {
            return VT_ENABLED.load(Ordering::Relaxed);
        }
        // Lazily attempt init so `Config::load()` ordering can't leave us
        // in a permanently-disabled state.
        init()
    }
}

/// How `navigator::clear_screen()` should clear the terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClearMethod {
    /// ANSI VT escape sequences; works on Windows 10/11 and all
    /// non-Windows terminals.
    Ansi,
    /// Win32 console API clear (space fill + cursor home), the legacy `cls`
    /// method for Windows 7 / 8 / 8.1 conhost where VT is absent.
    LegacyWin32,
}

/// Whether a Windows major version is a pre-Windows-10 release.
///
/// `sysinfo::System::os_version()` reports major `0` on Windows 7 / 8 / 8.1
/// (`CurrentMajorVersionNumber` only exists from Windows 10 onward), `10` on
/// Windows 10 and `11` on Windows 11.
pub fn is_legacy_windows_major(major: Option<u32>) -> bool {
    matches!(major, Some(m) if m < 10)
}

/// Pure selector so tests can cover every OS/version combination.
pub fn clear_method_for(windows: bool, windows_major: Option<u32>) -> ClearMethod {
    if windows && is_legacy_windows_major(windows_major) {
        ClearMethod::LegacyWin32
    } else {
        ClearMethod::Ansi
    }
}

#[cfg(windows)]
fn current_windows_major() -> Option<u32> {
    sysinfo::System::os_version().and_then(|v| {
        v.split_whitespace()
            .next()
            .and_then(|m| m.parse::<u32>().ok())
    })
}

#[cfg(not(windows))]
fn current_windows_major() -> Option<u32> {
    None
}

/// True on Windows 7 / 8 / 8.1 only; false on Windows 10/11 and all
/// non-Windows targets.
///
/// Used to refuse the TUI editor/explorer on legacy conhost and to pick the
/// legacy Win32 clear path. Never touches non-Windows behaviour.
pub fn legacy_windows_os() -> bool {
    #[cfg(test)]
    if let Some(forced) = legacy_override::get() {
        return forced;
    }
    clear_method_for(cfg!(windows), current_windows_major()) == ClearMethod::LegacyWin32
}

/// Clear method for the current process.
pub fn clear_method() -> ClearMethod {
    if legacy_windows_os() {
        ClearMethod::LegacyWin32
    } else {
        ClearMethod::Ansi
    }
}

#[cfg(test)]
mod legacy_override {
    use std::sync::atomic::{AtomicI8, Ordering};
    static STATE: AtomicI8 = AtomicI8::new(-1);
    pub(super) fn get() -> Option<bool> {
        match STATE.load(Ordering::SeqCst) {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
    pub(super) fn set(value: Option<bool>) {
        STATE.store(
            match value {
                Some(false) => 0,
                Some(true) => 1,
                None => -1,
            },
            Ordering::SeqCst,
        );
    }
}

#[cfg(test)]
pub(crate) struct LegacyWindowsGuard;

#[cfg(test)]
impl Drop for LegacyWindowsGuard {
    fn drop(&mut self) {
        legacy_override::set(None);
    }
}

/// Test-only override for `legacy_windows_os()`. Hold
/// `utils::test_support::lock_globals()` while it is alive.
#[cfg(test)]
pub(crate) fn legacy_windows_guard(value: bool) -> LegacyWindowsGuard {
    legacy_override::set(Some(value));
    LegacyWindowsGuard
}

/// Attempt to enable Virtual Terminal processing on Windows stdout/stderr.
///
/// Must be called at the very start of `main()`, before any colored output.
/// - Returns `true` when ANSI codes will render (VT on, Windows Terminal,
///   or stdout redirected / not a console).
/// - Returns `false` on legacy conhost (Win7/8 or hardened Admin conhost)
///   where the OS refuses `ENABLE_VIRTUAL_TERMINAL_PROCESSING` — callers
///   must then strip colors and use ASCII boxes.
///
/// Safe to call multiple times; the result is cached.
pub fn init() -> bool {
    #[cfg(not(windows))]
    {
        return true;
    }
    #[cfg(windows)]
    {
        if VT_INITIALIZED.load(Ordering::Relaxed) {
            return VT_ENABLED.load(Ordering::Relaxed);
        }
        let ok = enable_vt_processing();
        VT_ENABLED.store(ok, Ordering::Relaxed);
        VT_INITIALIZED.store(true, Ordering::Relaxed);
        ok
    }
}

#[cfg(windows)]
fn enable_vt_processing() -> bool {
    use windows_sys::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Console::{
        GetConsoleMode, GetStdHandle, SetConsoleMode, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
        STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
    };

    // If stdout isn't a console at all (piped/file), ANSI codes don't hurt
    // the console — downstream tools strip or keep them. Report success so
    // piped output keeps colors when the user wants them.
    if !std::io::stdout().is_terminal() {
        return true;
    }

    let mut all_ok = true;
    for std_handle in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
        unsafe {
            let handle: HANDLE = GetStdHandle(std_handle);
            if handle.is_null() || handle == INVALID_HANDLE_VALUE {
                continue; // handle unavailable — not fatal
            }
            let mut mode: u32 = 0;
            if GetConsoleMode(handle, &mut mode) == 0 {
                // Not a console (redirected handle) — fine, skip.
                continue;
            }
            // Only add the VT bit — never touch DISABLE_NEWLINE_AUTO_RETURN
            // (0x0008). Setting it makes `\n` move down without returning to
            // column 0, which staircases every println! on legacy conhost.
            let want = mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
            if want != mode && SetConsoleMode(handle, want) == 0 {
                // OS refused (pre-Win10 conhost, legacy mode) — legacy path.
                all_ok = false;
            }
        }
    }
    all_ok
}

/// Terminal capabilities detected at startup.
pub struct TerminalCapabilities {
    /// Whether ANSI escape codes render correctly (false on Win7/8 conhost)
    pub color: bool,
    /// Whether stdout is a real terminal (not piped/redirected)
    pub is_terminal: bool,
    /// Whether Termux environment is detected
    pub is_termux: bool,
}

/// Detect terminal capabilities at startup.
pub fn detect() -> TerminalCapabilities {
    // Explicit opt-outs always win, on every platform.
    let no_color_env = std::env::var_os("NO_COLOR").is_some()
        || matches!(std::env::var("TERM"), Ok(t) if t == "dumb" || t.is_empty());
    let is_terminal = std::io::stdout().is_terminal();
    let color = if no_color_env {
        false
    } else {
        ansi_supported()
    };
    TerminalCapabilities {
        color,
        is_terminal,
        is_termux: termux_detected(),
    }
}

/// Whether ASCII-only output should be used for icons etc.
pub fn ascii_fallback_needed() -> bool {
    let caps = detect();
    !caps.is_terminal || !caps.color
}

/// Platform default for the colour preference.
///
/// On for every terminal that can render ANSI (Windows 10/11 conhost,
/// Windows Terminal, macOS, Linux, Termux) and off only for legacy
/// Windows 7/8 conhost, where escape codes would print as garbage.
/// `NO_COLOR` / `TERM=dumb` still win at load time.
pub fn color_default() -> bool {
    ansi_supported()
}

/// Check ANSI color support.
///
/// On Windows this now means: VT processing could actually be enabled
/// (or we're inside Windows Terminal / VS Code / piped), NOT just
/// "OS version >= 10". Version-only checks were the bug: Win10/Admin
/// conhost reports 10.x but renders `[91m` garbage with VT off.
fn ansi_supported() -> bool {
    #[cfg(windows)]
    {
        // Modern hosts that interpret ANSI themselves regardless of conhost mode.
        if std::env::var_os("WT_SESSION").is_some() {
            return true;
        }
        if let Ok(prog) = std::env::var("TERM_PROGRAM") {
            if prog == "vscode" || prog == "WindowsTerminal" {
                return true;
            }
        }
        if termux_detected() {
            return true;
        }
        // Real check: can we enable VT on this console?
        // If the OS refuses (pre-Win10 conhost, legacy/Admin conhost),
        // legacy conhost cannot render even basic ANSI, so report false
        // and let callers strip colors + use ASCII boxes.
        vt_enabled()
    }
    #[cfg(not(windows))]
    {
        true
    }
}

fn termux_detected() -> bool {
    std::env::var("PREFIX").is_ok_and(|p| p.contains("/data/data/com.termux"))
}

/// Replace non-normal UI characters with simple ASCII equivalents when
/// `ui normal` (the default) or ASCII-fallback mode is active.
/// - Tree connectors `├── ` / `└── ` → `|-- ` / `` `-- ``; `↳` → `>`
/// - Corners/T-junctions → `+`
/// - Verticals → `|`
/// - Horizontals → `=`
/// - Braille spinner frames → `|`, `/`, `-`, `\`
pub fn asciify(s: &str) -> String {
    if !use_ascii_ui() {
        return s.to_string();
    }
    asciify_text(s)
}

fn asciify_text(s: &str) -> String {
    let replaced = s
        .replace("├──", "|--")
        .replace("└──", "`--")
        .replace('↳', ">");
    replaced
        .chars()
        .map(|c| match c {
            '╔' | '╗' | '╚' | '╝' | '╒' | '╕' | '╘' | '╛' | '╠' | '╣' | '╞' | '╡' | '╤' | '╧'
            | '╪' | '┌' | '┐' | '└' | '┘' | '├' | '┤' | '┬' | '┴' | '┼' => '+',
            '║' | '│' => '|',
            '═' | '─' => '=',
            '⠋' => '|',
            '⠙' => '/',
            '⠹' => '-',
            '⠸' => '\\',
            '⠼' => '|',
            '⠴' => '/',
            '⠦' => '-',
            '⠧' => '\\',
            '⠇' => '|',
            '⠏' => '/',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_windows_major_matches_pre_win10_only() {
        // Windows 7 (6.1), 8 (6.2), 8.1 (6.3) and the registry-absent
        // `CurrentMajorVersionNumber` (reported as 0) are legacy.
        assert!(is_legacy_windows_major(Some(0)));
        assert!(is_legacy_windows_major(Some(6)));
        // Windows 10 / 11 and unknown versions keep the ANSI path.
        assert!(!is_legacy_windows_major(Some(10)));
        assert!(!is_legacy_windows_major(Some(11)));
        assert!(!is_legacy_windows_major(None));
    }

    #[test]
    fn clear_method_uses_legacy_only_on_old_windows() {
        assert_eq!(clear_method_for(false, Some(6)), ClearMethod::Ansi);
        assert_eq!(clear_method_for(false, None), ClearMethod::Ansi);
        assert_eq!(clear_method_for(true, Some(0)), ClearMethod::LegacyWin32);
        assert_eq!(clear_method_for(true, Some(6)), ClearMethod::LegacyWin32);
        assert_eq!(clear_method_for(true, Some(10)), ClearMethod::Ansi);
        assert_eq!(clear_method_for(true, Some(11)), ClearMethod::Ansi);
        assert_eq!(clear_method_for(true, None), ClearMethod::Ansi);
    }

    #[test]
    fn legacy_override_drives_clear_method_and_restores() {
        let _g = crate::utils::test_support::lock_globals();
        let _guard = super::legacy_windows_guard(true);
        assert!(legacy_windows_os());
        assert_eq!(clear_method(), ClearMethod::LegacyWin32);
        drop(_guard);
        // Back to whatever this host really is (ANSI on Win10/11 and every
        // non-Windows host).
        assert_eq!(
            legacy_windows_os(),
            clear_method_for(cfg!(windows), current_windows_major())
                == ClearMethod::LegacyWin32
        );
    }

    #[test]
    fn normal_ui_converts_tree_box_and_spinner_chars() {
        assert_eq!(asciify_text("├── src"), "|-- src");
        assert_eq!(asciify_text("└── main.rs"), "`-- main.rs");
        assert_eq!(asciify_text("│   file"), "|   file");
        assert_eq!(asciify_text("↳ echo hi"), "> echo hi");
        assert_eq!(asciify_text("╔═╗║╚╝┌─┐│└┘"), "+=+|+++=+|++");
        assert_eq!(asciify_text("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"), "|/-\\|/-\\|/");
    }
}
