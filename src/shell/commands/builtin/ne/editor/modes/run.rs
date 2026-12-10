use anyhow::Result;
use crossterm::event::{EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;

use crate::shell::commands::builtin::ne::editor::types::RunMessage;
use crate::shell::commands::builtin::ne::editor::{Editor, Focus, Mode};
use crate::t;

impl Editor {
    pub(crate) fn handle_run_event(
        &mut self,
        ev: Event,
        stdout: &mut std::io::Stdout,
    ) -> Result<()> {
        if let Event::Resize(w, h) = ev {
            self.term_w = w as usize;
            self.term_h = h as usize;
            self.mark_all_dirty();
            return Ok(());
        }

        if let Event::Mouse(m) = ev {
            let eo = self.editor_offset();
            let col = m.column as usize;
            let split = self.run_split_row();

            // Any left click collapses multi-cursor insert, the panel
            // included: the click picks one place to work (VSCode).
            if matches!(
                m.kind,
                crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left)
            ) {
                self.leave_multi_cursor();
            }

            // Fixed 50% split: the separator row is not draggable and
            // consumes no mouse action.
            if (m.row as usize) == split {
                return Ok(());
            }

            if self.sidebar.open && col < eo {
                self.handle_mouse(m);
                return Ok(());
            }

            if m.row as usize >= split {
                match m.kind {
                    crossterm::event::MouseEventKind::ScrollUp if self.sv.run > 0 => {
                        self.sv.run = self.sv.run.saturating_sub(3);
                        self.mark_all_dirty();
                    }
                    crossterm::event::MouseEventKind::ScrollDown => {
                        let panel_h = self.run_panel_height();
                        let max = self.run_lines.len().saturating_sub(panel_h);
                        self.sv.run = (self.sv.run + 3).min(max);
                        self.mark_all_dirty();
                    }
                    _ => {}
                }
                return Ok(());
            }

            self.handle_mouse(m);
            return Ok(());
        }

        if !self.run_cmd_buf.is_empty() {
            if let Event::Key(KeyEvent {
                code,
                kind: KeyEventKind::Press,
                ..
            }) = ev
            {
                match code {
                    KeyCode::Esc => {
                        self.run_cmd_buf.clear();
                        self.mark_all_dirty();
                    }
                    KeyCode::Enter => {
                        let cmd = self.run_cmd_buf.clone();
                        self.run_cmd_buf.clear();
                        if let Some(rest) = cmd.strip_prefix(":run ") {
                            let rest = rest.trim();
                            if !rest.is_empty() {
                                // nerun.toml mapping always wins; explicit
                                // trailing text is ignored (see :run docs).
                                let _ = rest;
                                self.start_configured_run();
                            } else {
                                self.start_configured_run();
                            }
                        } else if cmd.trim() == ":run" {
                            self.start_configured_run();
                        } else if let Some(rest) = cmd.strip_prefix(":") {
                            let rest = rest.trim();
                            if !rest.is_empty() {
                                self.run_lines.clear();
                                self.sv.run = 0;
                                self.start_run(rest);
                            }
                        }
                        self.mark_all_dirty();
                    }
                    KeyCode::Backspace => {
                        self.run_cmd_buf.pop();
                        self.mark_all_dirty();
                    }
                    KeyCode::Char(c) => {
                        self.run_cmd_buf.push(c);
                        self.mark_all_dirty();
                    }
                    _ => {}
                }
            }
            return Ok(());
        }

        if let Event::Key(KeyEvent {
            code,
            modifiers,
            kind: KeyEventKind::Press,
            ..
        }) = &ev
        {
            let ctrl = modifiers.contains(KeyModifiers::CONTROL);
            if ctrl {
                match code {
                    KeyCode::Char('f') => {
                        self.focus = Focus::Editor;
                        self.mode = Mode::Search;
                        if self.has_selection() {
                            self.search.query = self.selected_text();
                        } else {
                            self.search.query.clear();
                        }
                        self.search.matches.clear();
                        self.search.match_idx = 0;
                        self.rebuild_search_matches();
                        if !self.search.matches.is_empty() {
                            self.jump_to_match(0);
                        }
                        self.mark_all_dirty();
                        return Ok(());
                    }
                    KeyCode::Char('n') => {
                        return Ok(());
                    }
                    KeyCode::Char('j') => {
                        self.focus = Focus::Editor;
                        self.prev_mode = Mode::Normal;
                        self.mode = Mode::Jump;
                        self.jump_buf.clear();
                        self.status_msg = None;
                        return Ok(());
                    }
                    KeyCode::Char('Q') => {
                        self.close_all_tabs();
                        self.focus = Focus::Editor;
                        return Ok(());
                    }
                    _ => {}
                }
            }
        }
        match ev {
            Event::Key(KeyEvent {
                code: KeyCode::Esc,
                kind: KeyEventKind::Press,
                ..
            }) => {
                if let Some(mut child) = self.run_child.take() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                self.last_run_cmd = self.run_executing.take();
                self.run_rx = None;
                self.run_lines.clear();
                self.sv.run = 0;
                self.run_panel_open = false;
                self.focus = Focus::Editor;
                let _ = execute!(stdout, EnableMouseCapture);
                self.mark_all_dirty();
            }
            Event::Key(KeyEvent {
                code: KeyCode::Char(':'),
                kind: KeyEventKind::Press,
                ..
            }) => {
                self.run_cmd_buf = ":".into();
                self.mark_all_dirty();
            }
            Event::Key(KeyEvent {
                code: KeyCode::Char('c'),
                modifiers: KeyModifiers::CONTROL,
                kind: KeyEventKind::Press,
                ..
            }) => {
                if let Some(mut child) = self.run_child.take() {
                    let _ = child.kill();
                    let _ = child.wait();
                    self.last_run_cmd = self.run_executing.take();
                    self.run_rx = None;
                    self.run_lines.push("^C".into());
                    let panel_h = self.run_panel_height();
                    self.sv.run = self.run_lines.len().saturating_sub(panel_h);
                    let _ = execute!(stdout, EnableMouseCapture);
                    self.mark_all_dirty();
                }
            }
            Event::Key(KeyEvent {
                code: KeyCode::Char('o'),
                modifiers: KeyModifiers::CONTROL,
                kind: KeyEventKind::Press,
                ..
            }) => {
                self.focus = Focus::Editor;
                self.mode = Mode::Insert;
                self.mark_all_dirty();
            }
            Event::Key(KeyEvent {
                code: KeyCode::Char('e'),
                modifiers: KeyModifiers::CONTROL,
                kind: KeyEventKind::Press,
                ..
            }) => {
                self.run_cmd_buf = ":".into();
                self.mark_all_dirty();
            }
            Event::Key(KeyEvent {
                code: KeyCode::Up,
                kind: KeyEventKind::Press,
                ..
            })
            | Event::Key(KeyEvent {
                code: KeyCode::Char('k'),
                kind: KeyEventKind::Press,
                ..
            }) if self.sv.run > 0 => {
                self.sv.run -= 1;
                self.mark_all_dirty();
            }
            Event::Key(KeyEvent {
                code: KeyCode::Down,
                kind: KeyEventKind::Press,
                ..
            })
            | Event::Key(KeyEvent {
                code: KeyCode::Char('j'),
                kind: KeyEventKind::Press,
                ..
            }) => {
                let panel_h = self.run_panel_height();
                if self.sv.run + panel_h < self.run_lines.len() {
                    self.sv.run += 1;
                    self.mark_all_dirty();
                }
            }
            Event::Key(KeyEvent {
                code: KeyCode::PageUp,
                kind: KeyEventKind::Press,
                ..
            }) => {
                let panel_h = self.run_panel_height();
                self.sv.run = self.sv.run.saturating_sub(panel_h);
                self.mark_all_dirty();
            }
            Event::Key(KeyEvent {
                code: KeyCode::PageDown,
                kind: KeyEventKind::Press,
                ..
            }) => {
                let panel_h = self.run_panel_height();
                let max = self.run_lines.len().saturating_sub(panel_h);
                self.sv.run = (self.sv.run + panel_h).min(max);
                self.mark_all_dirty();
            }
            Event::Key(KeyEvent {
                code: KeyCode::Home,
                kind: KeyEventKind::Press,
                ..
            }) => {
                self.sv.run = 0;
                self.mark_all_dirty();
            }
            Event::Key(KeyEvent {
                code: KeyCode::End,
                kind: KeyEventKind::Press,
                ..
            }) => {
                let panel_h = self.run_panel_height();
                self.sv.run = self.run_lines.len().saturating_sub(panel_h);
                self.mark_all_dirty();
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn start_run(&mut self, cmd_line: &str) {
        if let Some(mut old_child) = self.run_child.take() {
            let _ = old_child.kill();
            let _ = old_child.wait();
        }
        self.run_rx = None;
        self.run_executing = None;

        let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        let cmd_line = cmd_line.to_string();

        let child_result = {
            #[cfg(windows)]
            let shell = "cmd";
            #[cfg(windows)]
            let flag = "/C";
            #[cfg(not(windows))]
            let shell = "sh";
            #[cfg(not(windows))]
            let flag = "-c";
            std::process::Command::new(shell)
                .args([flag, &cmd_line])
                .current_dir(&cwd)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
        };

        match child_result {
            Ok(mut child) => {
                let (tx, rx) = std::sync::mpsc::channel::<RunMessage>();

                let stdout_pipe = child.stdout.take();
                let stderr_pipe = child.stderr.take();

                std::thread::spawn(move || {
                    use std::io::{BufRead, BufReader};

                    let read_pipe =
                        |reader: Option<Box<dyn std::io::Read + Send>>,
                         tx: &std::sync::mpsc::Sender<RunMessage>| {
                            if let Some(pipe) = reader {
                                let buf = BufReader::new(pipe);
                                for l in buf.lines().map_while(Result::ok) {
                                    if tx.send(RunMessage::Line(l)).is_err() {
                                        break;
                                    }
                                }
                            }
                        };

                    read_pipe(
                        stdout_pipe.map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
                        &tx,
                    );
                    read_pipe(
                        stderr_pipe.map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
                        &tx,
                    );

                    let _ = tx.send(RunMessage::Done);
                });

                self.run_rx = Some(rx);
                self.run_child = Some(child);
                self.run_executing = Some(cmd_line);
                self.run_lines.clear();
                self.sv.run = 0;
                self.run_panel_open = true;
                self.terminal = None;
                self.focus = Focus::Run;
                self.status_msg = None;
                self.mark_all_dirty();
            }
            Err(e) => {
                self.status_msg = Some(t!("editor.mode_run_err", e));
            }
        }
    }

    /// Run an arbitrary shell line in the embedded terminal panel
    /// (`:! <cmd>`): spawn the terminal on demand, send the command as
    /// typed input, and focus the terminal so output is visible there.
    pub(crate) fn run_in_terminal(&mut self, cmd_line: &str) {
        if cmd_line.trim().is_empty() {
            self.status_msg = Some(t!("editor.term_run_usage"));
            return;
        }
        if self.terminal.is_none() {
            let (tw, th) = self.terminal_pty_size();
            let term_h = th;
            let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
            match crate::shell::commands::builtin::ne::editor::terminal::TerminalState::spawn_ntc_shell(tw as u16, term_h, &cwd) {
                Ok(term) => {
                    self.terminal = Some(term);
                }
                Err(e) => {
                    self.status_msg = Some(t!("editor.mode_terminal_err", e));
                    return;
                }
            }
        }
        if let Some(term) = self.terminal.as_mut() {
            term.send_input(format!("{}\n", cmd_line.trim()).as_bytes());
        }
        self.run_panel_open = false;
        self.focus = Focus::Terminal;
        self.status_msg = None;
        self.mark_all_dirty();
    }

    /// `:run` via `nerun.toml`: resolve the active tab's extension to a
    /// configured command and execute it in the embedded terminal panel.
    ///
    /// Flow: auto-save (when enabled) → extension lookup → placeholder
    /// expansion (`$CWF` = current working file) → spawn/reuse terminal →
    /// send command as typed input (so it is visible) → focus terminal.
    pub(crate) fn start_configured_run(&mut self) {
        use crate::shell::commands::builtin::ne::editor::nerun::NeRunConfig;

        if self.is_scratch_path(&self.path) {
            self.status_msg = Some(t!("editor.nerun_no_file").into());
            return;
        }
        let cfg = NeRunConfig::load();
        if cfg.options.save_before_run && self.modified && !self.is_scratch_path(&self.path) {
            if let Err(e) = self.save() {
                self.status_msg = Some(t!("editor.nerun_save_failed", e));
                return;
            }
        }
        let file = self.path.clone();
        let Some(resolved) = cfg.resolve_with_fallback(&file) else {
            let ext = file
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default();
            let cfg_path = NeRunConfig::config_path()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "nerun.toml".into());
            self.status_msg = Some(t!("editor.nerun_no_runner", ext, cfg_path));
            return;
        };

        // Spawn the embedded ntc-shell terminal on demand (fixed 50%).
        // Fall back to the process CWD when the configured cwd does not
        // exist (e.g. unsaved parent).
        if self.terminal.is_none() {
            let (tw, th) = self.terminal_pty_size();
            let term_h = th;
            let cwd = if resolved.cwd.exists() {
                resolved.cwd.clone()
            } else {
                std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."))
            };
            match crate::shell::commands::builtin::ne::editor::terminal::TerminalState::spawn_ntc_shell(tw as u16, term_h, &cwd) {
                Ok(term) => {
                    self.terminal = Some(term);
                }
                Err(e) => {
                    self.status_msg = Some(t!("editor.mode_terminal_err", e));
                    return;
                }
            }
        }

        if let Some(term) = self.terminal.as_mut() {
            // The command itself is sent as shell input so it is visible
            // in the terminal alongside its output.
            term.send_input(format!("{}\n", resolved.command).as_bytes());
        }
        self.run_panel_open = false;
        self.focus = Focus::Terminal;
        self.status_msg = Some(t!("editor.nerun_running", resolved.name, resolved.command));
        self.mark_all_dirty();
    }

    pub(crate) fn run_panel_height(&self) -> usize {
        let split = self.run_split_row();
        self.term_h.saturating_sub(4).saturating_sub(split).max(3)
    }

    /// Fixed 50% split between the editor text field and the
    /// terminal/run panel. Border dragging is disabled.
    pub(crate) fn run_split_row(&self) -> usize {
        let max_split = self.term_h.saturating_sub(7).max(5);
        (self.term_h / 2).clamp(5, max_split)
    }

    /// Rect-box geometry of the terminal panel: `(top, left, right,
    /// bottom)` cell rows/cols, inclusive. Terminal panel only — the
    /// legacy run panel keeps its separator header. The box lives inside
    /// the panel rect: the top border replaces the old `─` separator, the
    /// side walls inset content by one column each, and the bottom border
    /// takes the last panel row.
    pub(crate) fn terminal_box(&self) -> (usize, usize, usize, usize) {
        let top = self.run_split_row();
        let bottom = top.saturating_add(self.run_panel_height());
        let left = self.editor_offset();
        let right = self.term_w.saturating_sub(2).max(left.saturating_add(2));
        (top, left, right, bottom)
    }

    /// Visible content size inside the terminal box: `(cols, rows)`.
    pub(crate) fn terminal_content_size(&self) -> (usize, usize) {
        let (top, left, right, bottom) = self.terminal_box();
        (
            right.saturating_sub(left + 1).max(1),
            bottom.saturating_sub(top + 1).max(1),
        )
    }

    pub(crate) fn terminal_content_rows(&self) -> usize {
        self.terminal_content_size().1
    }

    pub(crate) fn terminal_content_cols(&self) -> usize {
        self.terminal_content_size().0
    }

    /// PTY size for the embedded shell: exactly the panel's content grid.
    ///
    /// The child formats every full-width line it prints (rulers, boxes, the
    /// nav view, wrapped output) to the size it is given, so it must be told
    /// the grid the panel actually shows — not the whole window, which is
    /// several columns and rows larger and left the shell's rulers clipped.
    pub(crate) fn terminal_pty_size(&self) -> (u16, u16) {
        let (cols, rows) = self.terminal_content_size();
        (cols.max(1) as u16, rows.max(1) as u16)
    }
}
