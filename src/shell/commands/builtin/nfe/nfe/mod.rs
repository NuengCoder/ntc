pub(crate) mod cache;
pub(crate) mod drivers;
pub(crate) mod events;
pub(crate) mod fileops;
pub(crate) mod iip;
pub(crate) mod image;
pub(crate) mod kitty;
pub(crate) mod preload;
pub(crate) mod prompt;
pub(crate) mod render;
pub(crate) mod sixel;
pub(crate) mod state;

use crate::shell::commands::builtin::nfe::nfe::events::{handle_event, Action};
use crate::shell::commands::builtin::nfe::nfe::state::{NfeDefaults, NfeState};
use anyhow::Result;
use crossterm::cursor::{Hide, Show};
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::execute;
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use std::io::{stdout, Write};
use std::path::Path;
use std::time::{Duration, Instant};

/// Run the NTC File Explorer TUI starting at the given optional path.
pub fn run_explorer(path: Option<&Path>) -> Result<()> {
    if crate::utils::terminal::legacy_windows_os() {
        crate::output::print_error(&crate::t!("misc.nfe.legacy_windows_unsupported"));
        return Ok(());
    }
    let mut stdout = stdout();

    enter_tui(&mut stdout)?;

    let (w, h) = terminal::size()?;
    // `config nfe` defaults are read once here, so the state itself never
    // touches global config.
    let mut state = NfeState::with_defaults(path, NfeDefaults::from_config());
    state.term_w = w as usize;
    state.term_h = h as usize;

    // `NfeState::new` already loaded the listing; a second `reload()` here
    // only repeated the directory walk and the git probe before the first
    // frame.
    render_frame(&mut state, &mut stdout)?;

    while state.running {
        if !crossterm::event::poll(Duration::from_millis(50))? {
            // Idle tick: queue preloads for the visible page and adopt
            // anything that finished, so scrolling never waits on a
            // decode the user has already asked for.
            if state.tick() {
                render_frame(&mut state, &mut stdout)?;
            }
            continue;
        }

        let ev = crossterm::event::read()?;
        match handle_event(&mut state, ev)? {
            Action::Quit => break,
            Action::OpenEditor => {
                let entry = state.current_entry().cloned();
                if let Some(entry) = entry {
                    if !entry.is_dir {
                        leave_tui(&mut stdout)?;
                        crate::shell::commands::builtin::ne::editor::edit_file(&entry.path)?;
                        enter_tui(&mut stdout)?;
                        let (w2, h2) = terminal::size()?;
                        state.term_w = w2 as usize;
                        state.term_h = h2 as usize;
                        state.refresh();
                        render_frame(&mut state, &mut stdout)?;
                        continue;
                    }
                }
            }
            Action::Continue => {}
        }

        // Queue the visible page's previews even when keys are arriving
        // back-to-back (holding `j` never yields an idle tick).
        let _ = state.tick();
        render_frame(&mut state, &mut stdout)?;
    }

    leave_tui(&mut stdout)?;
    Ok(())
}

/// Compose a frame in memory and emit it with one write. Writing straight
/// into `Stdout` (1 KiB line buffer) let crossterm flush mid-frame, so slow
/// terminals briefly showed blank rows before numbers/names landed.
/// Explicit pixel flushes inside the renderer become no-ops on the buffer;
/// byte order is preserved, so Sixel/Kitty payloads still start at the
/// cursor position set before them.
fn render_frame(state: &mut NfeState, stdout: &mut impl Write) -> std::io::Result<()> {
    let mut frame: Vec<u8> = Vec::with_capacity(32 * 1024);
    let started = Instant::now();
    state.render(&mut frame)?;
    let bytes = frame.len();
    stdout.write_all(&frame)?;
    stdout.flush()?;
    crate::utils::frame_log::log("nfe", bytes, started.elapsed());
    Ok(())
}

fn enter_tui(stdout: &mut impl std::io::Write) -> std::io::Result<()> {
    execute!(stdout, EnterAlternateScreen, Hide, EnableMouseCapture)?;
    terminal::enable_raw_mode()?;
    Ok(())
}

fn leave_tui(stdout: &mut impl std::io::Write) -> std::io::Result<()> {
    terminal::disable_raw_mode()?;
    execute!(stdout, DisableMouseCapture, Show, LeaveAlternateScreen)?;
    Ok(())
}
