//! `open` — open a path with the program that fits it.
//!
//! A path typed on its own (`index.html`, `src/`) and a file double-clicked
//! through Windows' "Open with ntc" both land here. Which program runs is
//! decided by the path itself:
//!
//! - a directory opens in nfe, ntc's own file explorer (the OS file manager
//!   when there is no terminal to draw in);
//! - images, media, documents, archives, programs and web pages open in the
//!   program the OS already associates with them;
//! - every other file (text, source and unknown extensions) opens in ntc's
//!   own editor, `ne`.
//!
//! `-e` / `--edit` skips the OS and opens the file in the editor instead.
//! Nothing is bound as the default handler for its type: the installer only
//! adds ntc to the "Open with" list.

pub(crate) mod help;

use crate::navigator::Navigator;
use crate::output::{print_error, print_info};
use crate::t;
use anyhow::Result;
use std::path::{Path, PathBuf};

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};

/// What opening a path means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Route {
    /// Directory: nfe (or the OS file manager without a terminal).
    Folder,
    /// Text, source or an unknown extension: ntc's editor.
    Editor,
    /// Media, documents, archives, programs and web pages: the OS default
    /// program.
    External,
}

/// Extensions the OS keeps.
///
/// An image, a sound, a video or a document is not readable in a text editor,
/// and a browser renders a page better than any editor, so these go to the
/// program the OS already associates with them.
const EXTERNAL_EXTS: &[&str] = &[
    // Web and documents
    "html", "htm", "xhtml", "svg", "pdf", "epub", "mobi", "doc", "docx", "odt", "rtf", "xls",
    "xlsx", "ods", "ppt", "pptx", "odp",
    // Images
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "tif", "tiff", "heic", "avif",
    // Audio and video
    "mp3", "wav", "flac", "ogg", "m4a", "mp4", "mkv", "mov", "avi", "webm",
    // Archives and installers
    "zip", "7z", "rar", "tar", "gz", "bz2", "xz", "zst", "iso", "msi", "exe", "apk", "deb",
    "rpm", "dmg",
];

/// How `open` should handle `path`.
pub(crate) fn route(path: &Path) -> Route {
    if path.is_dir() {
        return Route::Folder;
    }
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if EXTERNAL_EXTS.contains(&ext.as_str()) {
        return Route::External;
    }
    // A file with an unknown extension can still be a compiled artifact or a
    // database. The editor is a text editor, so a body with NUL bytes goes to
    // the OS instead of being shown as garbage.
    if looks_binary(path) {
        return Route::External;
    }
    Route::Editor
}

/// True when the first block has NUL bytes, outside a UTF-16 byte-order mark.
fn looks_binary(path: &Path) -> bool {
    use std::io::Read;
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut buf = [0u8; 8192];
    let read = file.read(&mut buf).unwrap_or(0);
    let head = &buf[..read];
    if head.starts_with(&[0xFF, 0xFE]) || head.starts_with(&[0xFE, 0xFF]) {
        return false;
    }
    head.contains(&0)
}

/// A typed line that is really a path, or `None` when the line is a command.
///
/// This is what makes `ntc index.html` open the file instead of handing the
/// word to the system command runner, where it would fail as "not
/// recognized". A bare word with neither an extension nor a separator is left
/// alone: that is a mistyped command far more often than a file.
pub(crate) fn bare_path(input: &str, cwd: &Path) -> Option<PathBuf> {
    let raw = input.trim();
    if raw.is_empty() {
        return None;
    }
    let quoted = (raw.starts_with('"') && raw.ends_with('"'))
        || (raw.starts_with('\'') && raw.ends_with('\''));
    if !quoted && raw.contains(char::is_whitespace) {
        return None;
    }
    let unquoted = if quoted { &raw[1..raw.len() - 1] } else { raw };
    if unquoted.is_empty() {
        return None;
    }
    let expanded = PathBuf::from(crate::utils::paths::expand_path_str(unquoted));
    let path = if expanded.is_absolute() {
        expanded
    } else {
        cwd.join(expanded)
    };
    if !path.exists() {
        return None;
    }
    if path.is_dir() {
        return Some(path);
    }
    // `./deploy.sh` and `build.bat` were runnable before `open` existed and
    // still are: only plain files are opened here.
    if runs_as_program(&path) {
        return None;
    }
    let has_ext = path.extension().is_some();
    let has_sep = unquoted.contains('/') || unquoted.contains('\\');
    (has_ext || has_sep).then_some(path)
}

/// Extensions Windows executes instead of handing to an application.
const EXEC_EXTS: &[&str] = &["exe", "bat", "cmd", "com", "msi", "ps1"];

/// True when a typed bare name should keep running as a program.
fn runs_as_program(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = path.metadata() {
            if meta.permissions().mode() & 0o111 != 0 {
                return true;
            }
        }
    }
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| EXEC_EXTS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// `open [-e|--edit] <path>` — one path per call.
pub(crate) fn cmd_open(args: &str, nav: &mut Navigator) -> Result<bool> {
    let (force_editor, raw) = split_edit_flag(args.trim());
    if raw.is_empty() {
        print_error(&t!("cmd.open.usage"));
        return Ok(false);
    }
    let expanded = PathBuf::from(crate::utils::paths::expand_path_str(raw));
    let path = if expanded.is_absolute() {
        expanded
    } else {
        nav.current_path().join(expanded)
    };
    open_path_with(&path, force_editor, nav)
}

/// Split a leading `-e` / `--edit` from the path, so a name is never mistaken
/// for the flag.
fn split_edit_flag(raw: &str) -> (bool, &str) {
    for flag in ["--edit", "-e"] {
        if raw == flag {
            return (true, "");
        }
        if let Some(rest) = raw.strip_prefix(flag) {
            if rest.starts_with(char::is_whitespace) {
                return (true, rest.trim_start());
            }
        }
    }
    (false, raw)
}

/// Open `path` the way [`route`] says, without argument parsing.
pub(crate) fn open_path(path: &Path, nav: &mut Navigator) -> Result<bool> {
    open_path_with(path, false, nav)
}

/// Open `path`, in the editor when `force_editor` is set.
pub(crate) fn open_path_with(
    path: &Path,
    force_editor: bool,
    _nav: &mut Navigator,
) -> Result<bool> {
    if !path.exists() {
        print_error(&t!("cmd.open.not_found", path.display()));
        return Ok(false);
    }
    // A directory has no text to edit, so `-e` leaves it to the file manager.
    let decided = if force_editor && !path.is_dir() {
        Route::Editor
    } else {
        route(path)
    };
    match decided {
        // A folder is a browser job, and ntc has its own: nfe. Without a
        // terminal (a pipe, a script) a full-screen browser has nowhere to
        // draw, so the OS file manager still gets those.
        Route::Folder => {
            if terminal_for_tui() {
                super::nfe::nfe::run_explorer(Some(path))?;
            } else {
                launch(path, &t!("cmd.open.opened_folder", path.display()));
            }
        }
        Route::Editor => {
            if std::env::var("NTC_IN_EDITOR").is_ok() {
                print_error(&t!("misc.ne.already_in_editor"));
                return Ok(false);
            }
            super::ne::launch_ne_editor(path.to_path_buf(), None);
        }
        Route::External => launch(path, &t!("cmd.open.opened_external", path.display())),
    }
    Ok(false)
}

/// Hand `path` to the OS default program and report what was opened.
fn launch(path: &Path, message: &str) {
    match spawn_default(path) {
        Ok(()) => print_info(message),
        Err(err) => print_error(&t!("cmd.open.launch_failed", default_program(), err)),
    }
}

/// True when a full-screen TUI can be drawn: both streams must be a real
/// terminal, so a piped or redirected `open` never garbles its output.
fn terminal_for_tui() -> bool {
    use std::io::IsTerminal;
    std::io::stdout().is_terminal() && std::io::stdin().is_terminal()
}

/// Name of the program that opens a path on this platform.
fn default_program() -> &'static str {
    if cfg!(windows) {
        "cmd"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    }
}

#[cfg(windows)]
fn spawn_default(path: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    // cmd.exe, not Rust, parses this line, so the argument must reach it
    // exactly as typed. `raw_arg` skips Rust's quoting, which would turn the
    // quotes into `\"` and make `start` look for a file whose name begins
    // with a backslash.
    let mut cmd = std::process::Command::new("cmd");
    cmd.raw_arg(windows_start_line(path));
    detached(cmd)
}

/// The `cmd /C` line that opens `path` with its default handler.
#[cfg(windows)]
fn windows_start_line(path: &Path) -> String {
    // `start` treats the first quoted argument as a window title, so an empty
    // title comes first; the path is quoted because cmd.exe would otherwise
    // end the command at an `&` in the name.
    format!("/C start \"\" {}", quote_windows_path(path))
}

/// `path` as one quoted argument for cmd.exe: backslashes and no trailing
/// separator, so `open src/` hands over a folder path rather than a broken one.
#[cfg(windows)]
fn quote_windows_path(path: &Path) -> String {
    let mut text = path.display().to_string().replace('/', "\\");
    while text.len() > 3 && text.ends_with('\\') {
        text.pop();
    }
    format!("\"{}\"", text)
}

#[cfg(not(windows))]
fn spawn_default(path: &Path) -> std::io::Result<()> {
    let mut cmd = std::process::Command::new(default_program());
    cmd.arg(path);
    detached(cmd)
}

/// Start `cmd` fully detached from this process.
///
/// The launcher must not inherit ntc's streams: a browser or file manager
/// holding the terminal (or a pipe ntc writes into) keeps the caller alive
/// after ntc is done. With NUL streams the child can neither block our
/// output nor wait on our input, and it is reaped in the background so the
/// shell never collects a zombie.
fn detached(mut cmd: std::process::Command) -> std::io::Result<()> {
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut child = cmd.spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "open",
    aliases: &[],
    help_topic: Some("open"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &crate::shell::commands::core::completion::EMPTY,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_open),
};

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ntc-open-{}-{}-{}",
            name,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn folders_and_media_go_to_the_os_and_files_go_to_the_editor() {
        let dir = temp_dir("route");
        assert_eq!(route(&dir), Route::Folder);
        std::fs::write(dir.join("shot.png"), [0u8; 4]).unwrap();
        assert_eq!(route(&dir.join("shot.png")), Route::External);
        std::fs::write(dir.join("clip.mp4"), [0u8; 4]).unwrap();
        assert_eq!(route(&dir.join("clip.mp4")), Route::External);
        // A name the editor cannot show as text goes to the OS too.
        std::fs::write(dir.join("blob.dat"), [0u8, 0u8, 1, 2]).unwrap();
        assert_eq!(route(&dir.join("blob.dat")), Route::External);

        std::fs::write(dir.join("page.html"), "<p>hi</p>").unwrap();
        assert_eq!(route(&dir.join("page.html")), Route::External);
        std::fs::write(dir.join("notes.md"), "# hi").unwrap();
        assert_eq!(route(&dir.join("notes.md")), Route::Editor);
        std::fs::write(dir.join("main.rs"), "fn main() {}").unwrap();
        assert_eq!(route(&dir.join("main.rs")), Route::Editor);
        // An unknown extension is still text until the bytes say otherwise.
        std::fs::write(dir.join("notes.file"), "hello").unwrap();
        assert_eq!(route(&dir.join("notes.file")), Route::Editor);
        // UTF-16 text keeps its NUL bytes and stays in the editor.
        std::fs::write(dir.join("wide.txt"), [0xFF, 0xFE, b'h', 0, b'i', 0]).unwrap();
        assert_eq!(route(&dir.join("wide.txt")), Route::Editor);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_bare_existing_path_is_opened_and_a_command_is_not() {
        let dir = temp_dir("bare");
        std::fs::write(dir.join("notes.md"), "# hi").unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();

        assert_eq!(bare_path("notes.md", &dir), Some(dir.join("notes.md")));
        assert_eq!(bare_path("src", &dir), Some(dir.join("src")));
        assert_eq!(bare_path("./src", &dir), Some(dir.join("./src")));
        assert_eq!(bare_path("\"notes.md\"", &dir), Some(dir.join("notes.md")));

        // No extension and no separator: a command, not a file.
        std::fs::write(dir.join("build"), "x").unwrap();
        assert_eq!(bare_path("build", &dir), None);
        // A script keeps running instead of opening in the pager.
        std::fs::write(dir.join("deploy.bat"), "echo hi").unwrap();
        assert_eq!(bare_path("deploy.bat", &dir), None);
        // Missing paths and real command lines stay with the system runner.
        assert_eq!(bare_path("missing.md", &dir), None);
        assert_eq!(bare_path("cp a b", &dir), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_edit_flag_is_split_off_the_path() {
        assert_eq!(split_edit_flag("-e notes.md"), (true, "notes.md"));
        assert_eq!(split_edit_flag("--edit  notes.md"), (true, "notes.md"));
        assert_eq!(split_edit_flag("notes.md"), (false, "notes.md"));
        assert_eq!(split_edit_flag("--editor notes.md"), (false, "--editor notes.md"));
        assert_eq!(split_edit_flag("-e"), (true, ""));
        // A file whose name starts with `-e` keeps its name.
        assert_eq!(split_edit_flag("-entry.md"), (false, "-entry.md"));
    }

    #[test]
    fn default_program_matches_the_platform() {
        let program = default_program();
        if cfg!(windows) {
            assert_eq!(program, "cmd");
        } else if cfg!(target_os = "macos") {
            assert_eq!(program, "open");
        } else {
            assert_eq!(program, "xdg-open");
        }
    }

    #[cfg(windows)]
    #[test]
    fn start_line_quotes_the_path_and_drops_a_trailing_separator() {
        assert_eq!(
            windows_start_line(Path::new(r"C:\work\index.html")),
            r#"/C start "" "C:\work\index.html""#
        );
        assert_eq!(
            windows_start_line(Path::new("C:/work/a & b/")),
            r#"/C start "" "C:\work\a & b""#
        );
    }
}
