/// Version stamp embedded as the last line of generated files.
/// Bump when the content changes so stale copies can be refreshed.
#[allow(dead_code)] // retained public API
pub const WELCOME_VERSION: u32 = 9;
const WELCOME_STAMP: &str = "<!-- ntc-welcome v11 -->";

pub fn generate_welcome_content() -> String {
    format!(
        r#"
╔═══════════════════════════════════════════════════════════════╗
║                    Welcome to ntcEditor                       ║
║                                                               ║
╚═══════════════════════════════════════════════════════════════╝

A terminal code editor built in Rust, part of ntc.
Press ? in Normal mode for the full help screen.

Modes — Normal is home; Esc steps back to it (prompts return to the
mode they came from):
  Normal   single-letter verbs, nothing is typed
  Insert   actually edit text   (i from Normal, Esc / Ctrl+Q back)
  Visual   select text          (v from Normal, Esc back)
  Query    /commands            (q from Normal, Ctrl+Alt+Q from Insert)
  Command  :commands            (: or ; from Normal)
  Gmode    g then a verb        (g from Normal, Ctrl+G from Insert)
  Help     ?                    (Esc or q back)
  Panels   t terminal · e explorer · b finder · f search ·
           u encoding · Ctrl+J jump

Normal mode:
  i / v / q      Insert / Visual / Query
  x / c          Save / copy (the selection, else the whole line)
  e / b          File explorer / fuzzy file finder
  f / t / u      Search / terminal panel / encoding picker
  n / m          New file / new directory (Enter creates, Esc cancels)
  g / Ctrl+J     Gmode menu / jump to line
  : or ; then cmd  Command mode
  ? / 0          Help / quit (asks first if there are unsaved edits)
  h j k l        move — also a=left s=down w=up d=right, and arrows
  Shift+dir      extend selection
  Ctrl+h / Ctrl+l  previous / next word (also Ctrl+Left/Right)
  Home / End     first non-blank <-> column 0 / line end
  Ctrl+Home/End  file start / file end     PgUp/PgDn  page up / down
  Alt+Left/Right pan horizontally          Esc  clear extra cursors

Insert mode:
  Esc / Ctrl+Q   back to Normal (Esc closes popups, then cursors first)
  Ctrl+S         save              Ctrl+Z / Ctrl+R  undo / redo
  Ctrl+A / C / X / V  select all / copy / cut / paste text
  Ctrl+P / Alt+V paste image       Ctrl+Y  yank line
  Ctrl+D         cursor at next occurrence (Ctrl+Alt+D adds one below)
  Ctrl+K / L / M kill line / select line / split line
  Tab / Shift+Tab  indent / dedent      Alt+Up/Down  move line
  Ctrl+F         search            Ctrl+B  file finder
  Ctrl+N         toggle completion, signature help and hover
  Ctrl+T         terminal panel    Ctrl+G  gmode
  Ctrl+E         file explorer     Ctrl+W  visual
  Ctrl+:/Ctrl+;  command mode      F3 / Shift+F3  next / prev match
  Tab / Enter    accept a completion (Up/Down cycle, PgUp/PgDn page)
  Home / End     first non-blank / line end    Ctrl+Home/End  file

Visual mode:
  i              enter Insert (keeps selection)
  s              save              u / r  undo / redo
  c / x / p      copy / cut / paste     a  select-all toggle
  y              yank the current line  Ctrl+L  select the line
  d              hop to the next occurrence, keeping this one lit
  w              clear those lit marks
  Alt+k / Alt+j  move the selected block up / down
  Alt+h / Alt+l  dedent / indent the selected block
  Alt+Left/Right slide the selection one character each way
  Space / Backspace  add / remove a space at the selection
  q / g / f / e / : / Ctrl+J   query, gmode, search, explorer,
                 command, jump (the selection survives q and i)

Gmode (press g, type, Enter):
  t / T          next / previous tab     t<N> / T<N>  go to tab N
  qt / aqt       close this tab / close all tabs
  n <name>       new file from the template, then open it
  m <name>       new directory
  <number>       go to that line
  i / v / e      insert / visual / explorer
  u / r          undo / redo             q  quit

Commands (press : or ; then type):
  :w  :wq  :q  :q!   save, save+quit, quit (all prompt when dirty)
  :e!                reload from disk, discarding edits
  :u / :r            undo / redo
  :ne <file>         open an existing file (errors when missing)
  :ne --init <file>  create a file from the init template
  :ne --super <file> create a file from the super template
  :touch <f> :mkf <f>  create a file and open it
  :mkdir <d> :mkd <d>  create a directory
  :rmd <d> / :rmf <f>  delete a directory / a file
  :cd <path>  :back [N]  change directory / go up N levels
  :gosc  :gos <N>    browse subdirectories / enter the Nth one
  :gs <pattern>      search file contents across the project
  :theme <name>      switch theme (bare :theme shows the current one)
  :tp  :tp-add <n>   jump to / save a teleport point
  :git diff (:gd)  :git blame (:blame)   diff / blame the file
  :auto on|off       auto-save (on by default)
  :syntax on|off     syntax highlighting      :lsp  toggle the service
  :run               run this file via nerun.toml in the terminal
  :! <cmd>           run a shell command in the terminal panel
  :x :i :v :h :f :e :b   query, insert, visual, help, search,
                     explorer, toggle sidebar

Query mode (q in Normal, Ctrl+Alt+Q in Insert, :x in Command):
  Leading / is optional — `s "hi"` works like `/s "hi"`.
  Esc exits (typing q is safe); Enter runs and stays; ; chains.
  /s "text"      select next occurrence (wraps, repeat to walk)
  (bare /s)      select word under cursor
  /l N           go to line N (cursor to line start)
  /sa "text"     select all occurrences in buffer
  /sal           select all lines
  /sl N          select line N (/sl A B range, /sl A , B , … discrete)
  /rp <f> <r>    replace in selection (quote multi-word: /rp "a b" "c")
  /add <t> to #end|#start|#hm   append/prepend on selected lines
  /rm <t> from #end|#start|#hm  strip prefix/suffix on selected lines
  /set <p> to #end|#start|#hm   align first occurrence on selected lines
  /z [#hm|#end|#start]  add cursor per selected line, then Insert
  /c | /cs       clear selection        /undo  /redo  /help
  /up / /low     case of selection (aliases: /upper /lower)
  /exit /quit    leave Query for the mode you came from
  /qal add|rm|info|edit|rnm|list|run    query aliases
  <name> [args]  run alias directly (no / needed)
  ${{1}} ${{N:-def}} ${{N[]}}  alias params (positional / default / rest)
  /rp /add /rm /set /up /low all need a selection.

Language service (.mq4/.mq5/.mqh and .ntc):
  Just type — Up/Down cycle, Enter or Tab accepts, Esc dismisses.
  Accepting name( opens signature help; the active
  parameter is highlighted, PgUp/PgDn page the list.
  member completion after obj. — private members excluded.

Beyond the keys:
  Mouse is on — click to place the cursor, drag to select, Ctrl+click
  to select from the cursor, wheel to scroll (Alt+wheel pans), click a
  tab to switch or its X to close. Shift+click is reserved by most
  terminals for their own text selection.
  Alt+click adds a cursor and switches Normal, Visual, Insert and Nfe
  to multi-cursor insert; Alt+click an existing cursor to drop it, and
  any plain click (or Esc) leaves multi-cursor for plain Insert.
  Tabs hold up to 32 open files; drive them with gmode t/T/qt/aqt.
  Session — tabs, cursor and scroll come back next launch in the
  same directory; after a crash a snapshot is offered for recovery.
  Auto-save is on by default — :auto off to stop it.
  External edits (vscode, vim, MetaEditor, …) reload
  automatically while the buffer is clean; with unsaved
  edits you get a warning instead — :e! loads the disk copy.

{stamp}
"#,
        stamp = WELCOME_STAMP
    )
}

/// True when `content` is an outdated generated welcome file:
/// a previous stamped version, or the legacy unstamped text
/// (recognized by its old keybinding lines). User-edited files
/// never match and are left alone.
pub fn is_stale_welcome(content: &str) -> bool {
    if content.contains("ntc-welcome v") {
        return !content.contains(WELCOME_STAMP);
    }
    content.contains("Welcome to ntcEditor") && content.contains("Ctrl + O")
}

/// Where the generated welcome buffer lives: ntc's own config directory, never
/// the current working directory (a `ne` in any folder opens the same file).
pub fn welcome_file_path() -> std::path::PathBuf {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("ntc");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("welcome.ntcEditor")
}

/// Overwrite `path` with fresh welcome content when it is missing or no
/// longer matches this build. The file is generated, so every `ne` picks up
/// new help text instead of showing a stale copy. Returns true when written.
pub fn refresh_welcome_file(path: &std::path::Path) -> bool {
    let fresh = generate_welcome_content();
    let needs_write = match std::fs::read_to_string(path) {
        Ok(content) => is_stale_welcome(&content) || content != fresh,
        Err(_) => true,
    };
    if needs_write {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        return std::fs::write(path, fresh).is_ok();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_content_is_current() {
        let content = generate_welcome_content();
        assert!(content.contains(WELCOME_STAMP));
        assert!(!is_stale_welcome(&content));
        // Must document the modes/keys that actually exist.
        for must in [
            "Esc",
            "Ctrl+Q",
            ":e!",
            "Up/Down",
            "signature help",
            ".mq4",
            ".ntc",
            "/sa",
            "/sl",
            "/rp",
            "/c | /cs",
            "qal",
            // Insert-mode keys as bound in modes/insert.rs.
            "Ctrl+B",
            "Ctrl+E",
            "Ctrl+W",
            "Ctrl+:/Ctrl+;",
            // Gmode tab verbs as handled in modes/gmode.rs.
            "qt / aqt",
            "t<N> / T<N>",
            // Truthful :ne behaviour (open only, never creates).
            "errors when missing",
            ":ne --init",
            // Mouse selection gesture that terminals do not swallow.
            "Ctrl+click",
            // VSCode-style multi-cursor gesture.
            "Alt+click",
        ] {
            assert!(content.contains(must), "missing {}", must);
        }
        // Must not document the removed legacy keymap.
        assert!(!content.contains("Ctrl + O"));
        assert!(!content.contains("Jump mode"));
        // Must not repeat the old Insert-mode mistakes:
        // Ctrl+N is the language service, not the file finder.
        assert!(!content.contains("^N=files"));
    }

    #[test]
    fn welcome_file_is_ntc_owned_not_cwd_owned() {
        let path = welcome_file_path();
        assert_eq!(
            path.file_name().and_then(|n| n.to_str()),
            Some("welcome.ntcEditor")
        );
        assert!(
            path.components()
                .any(|c| c.as_os_str().to_string_lossy() == "ntc"),
            "welcome path should live under the ntc config dir: {}",
            path.display()
        );
    }

    #[test]
    fn refresh_rewrites_stale_and_changed_copies() {
        let dir = std::env::temp_dir().join(format!("ntc-welcome-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("welcome.ntcEditor");
        std::fs::write(&path, "<!-- ntc-welcome v10 -->\nold").unwrap();
        assert!(refresh_welcome_file(&path));
        assert!(std::fs::read_to_string(&path)
            .unwrap()
            .contains(WELCOME_STAMP));
        // Already current: nothing to rewrite.
        assert!(!refresh_welcome_file(&path));
        // A generated file never stays out of date, even if edited.
        std::fs::write(&path, "my notes").unwrap();
        assert!(refresh_welcome_file(&path));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stale_detection() {
        assert!(is_stale_welcome("<!-- ntc-welcome v1 -->\nold"));
        assert!(is_stale_welcome(
            "Welcome to ntcEditor\nCtrl + O  ->  Start Editing"
        ));
        assert!(!is_stale_welcome("my own notes\nWelcome to ntcEditor"));
        assert!(!is_stale_welcome("anything without markers"));
    }
}
