use crossterm::cursor::MoveTo;
use crossterm::queue;
use crossterm::style::{
    Attribute, Color as CxColor, Print, ResetColor, SetAttribute, SetBackgroundColor,
    SetForegroundColor,
};
use crossterm::terminal::{Clear, ClearType};

use super::super::{Editor, Focus};
use crate::shell::pipeline::strip_ansi_text;
use crate::t;
use crate::utils::ansi_text::{expand_tabs, sanitize_control, truncate_visible, visible_width};

impl Editor {
    pub(crate) fn render_run_panel(&self, stdout: &mut impl std::io::Write) -> std::io::Result<()> {
        let theme = self.theme();
        let split = self.run_split_row();
        let panel_top = split + 1;
        let panel_h = self.run_panel_height();
        let cols = self.term_w;
        let eo = self.editor_offset();
        let editor_cols = cols.saturating_sub(eo);

        for row in split..panel_top + panel_h {
            queue!(
                stdout,
                MoveTo(eo as u16, row as u16),
                Clear(ClearType::UntilNewLine)
            )?;
        }

        let sep_title = if let Some(ref cmd) = self.run_executing {
            format!(" {} {} ", t!("editor.panel_executing"), cmd)
        } else if let Some(ref cmd) = self.last_run_cmd {
            format!(
                " {} {}  ({} {}) ",
                t!("editor.panel_run"),
                cmd,
                self.run_lines.len(),
                t!("editor.panel_lines")
            )
        } else {
            format!(
                " {}  ({} {}, {}) ",
                t!("editor.panel_run_output"),
                self.run_lines.len(),
                t!("editor.panel_lines"),
                t!("editor.panel_run_hint")
            )
        };
        let sep_fill = editor_cols.saturating_sub(sep_title.chars().count());
        let sep = format!("{}{}", sep_title, "\u{2500}".repeat(sep_fill));
        let sep_fg = if self.focus == Focus::Run {
            theme.editor.run_header_fg
        } else {
            theme.editor.run_header_unfocused_fg
        };
        queue!(
            stdout,
            MoveTo(eo as u16, split as u16),
            SetForegroundColor(sep_fg.to_crossterm()),
            Print(&sep),
            ResetColor,
        )?;

        let use_color = self.use_color();
        for i in 0..panel_h {
            let idx = self.sv.run + i;
            let row = panel_top + i;
            let line = self.run_lines.get(idx).map(|s| s.as_str()).unwrap_or("~");
            // Child output arrives with colour codes and possibly raw control
            // bytes: strip the escapes, escape the rest, align tabs, then clip
            // by visible width (never by byte count).
            let clean = expand_tabs(
                &sanitize_control(&strip_ansi_text(line)),
                self.editor_cfg.tabs_other.max(1),
            );
            let truncated = truncate_visible(&clean, editor_cols);
            if use_color {
                queue!(
                    stdout,
                    MoveTo(eo as u16, row as u16),
                    SetBackgroundColor(theme.editor.run_panel_bg.to_crossterm()),
                    SetForegroundColor(theme.editor.run_output_fg.to_crossterm()),
                    Print(truncated),
                    ResetColor,
                    Clear(ClearType::UntilNewLine),
                )?;
            } else {
                queue!(
                    stdout,
                    MoveTo(eo as u16, row as u16),
                    Print(truncated),
                    ResetColor,
                    Clear(ClearType::UntilNewLine),
                )?;
            }
        }

        Ok(())
    }

    /// Cheap hash of everything the sidebar paints from. A frame whose
    /// signature matches the last painted one is skipped entirely, so
    /// cursor blinks and text edits no longer repaint the whole tree.
    fn sidebar_paint_sig(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.term_h.hash(&mut h);
        self.sidebar_cols().hash(&mut h);
        self.sidebar.scroll.hash(&mut h);
        self.sidebar.selected.hash(&mut h);
        self.sidebar.revision.hash(&mut h);
        self.sidebar.git_revision.hash(&mut h);
        self.editor_cfg.color_enabled.hash(&mut h);
        self.path.hash(&mut h);
        h.finish()
    }

    pub(crate) fn render_sidebar(
        &mut self,
        stdout: &mut impl std::io::Write,
    ) -> std::io::Result<()> {
        let sig = self.sidebar_paint_sig();
        if self.sidebar.last_paint_sig == Some(sig) {
            return Ok(());
        }
        let theme = self.theme();
        let use_color = self.use_color();
        // Refreshed on a worker thread by the event loop, never here: the
        // paint path must not block on a `git status` spawn.
        let git_map = &self.sidebar.git_map;
        let content_top = 0;
        let rows = self.term_h;
        let sw = self.sidebar_cols();
        let nodes = &self.sidebar.nodes;
        let scroll = self.sidebar.scroll;
        let num_visible = rows.min(nodes.len().saturating_sub(scroll));
        let total_nodes = nodes.len();
        let sb_col = sw.saturating_sub(1);
        // Node numbers are 1-based positions in the flattened tree, so
        // expanding/collapsing a directory renumbers everything below it.
        let num_w = total_nodes.to_string().len().max(2);
        let num_fg = if use_color {
            theme.editor.gutter_text.to_crossterm()
        } else {
            theme.editor.sidebar_selected.to_crossterm()
        };

        let vscroll_thumb_start: Option<usize>;
        let vscroll_thumb_height: usize;
        if total_nodes > rows {
            let avail = rows;
            vscroll_thumb_height = (avail * rows / total_nodes).max(1);
            let max_scroll = total_nodes.saturating_sub(1);
            vscroll_thumb_start = Some(scroll * (avail - vscroll_thumb_height) / max_scroll);
        } else {
            vscroll_thumb_start = None;
            vscroll_thumb_height = 0;
        }

        for i in 0..rows {
            let sy = content_top + i;
            let has_node = i < num_visible;
            let is_selected = has_node && (scroll + i) == self.sidebar.selected;
            let bg = if is_selected {
                theme.editor.sidebar_selected_bg.to_crossterm()
            } else {
                theme.editor.sidebar_bg.to_crossterm()
            };
            queue!(
                stdout,
                MoveTo(0, sy as u16),
                SetBackgroundColor(bg),
                Print(" ".repeat(sw)),
            )?;

            if has_node {
                let idx = scroll + i;
                let node = &nodes[idx];
                let is_open = node.path == self.path;

                if sw > num_w {
                    let label = format!("{:>width$} ", idx + 1, width = num_w);
                    queue!(
                        stdout,
                        MoveTo(1, sy as u16),
                        SetForegroundColor(if is_selected && use_color {
                            theme.editor.sidebar_selected.to_crossterm()
                        } else {
                            num_fg
                        }),
                        Print(label),
                    )?;
                }

                // 1 margin + number field + its trailing space.
                let mut x = 2 + num_w + node.depth * 2;
                if x < sw {
                    if node.is_dir {
                        let ind = if node.expanded { "-" } else { "+" };
                        let ind_fg = if use_color {
                            theme.editor.sidebar_dir.to_crossterm()
                        } else {
                            theme.editor.sidebar_file.to_crossterm()
                        };
                        queue!(
                            stdout,
                            MoveTo(x as u16, sy as u16),
                            SetForegroundColor(ind_fg),
                            Print(ind),
                        )?;
                        x += 2;
                    } else {
                        let dot_fg = if use_color {
                            theme.editor.gutter_text.to_crossterm()
                        } else {
                            theme.editor.sidebar_file.to_crossterm()
                        };
                        queue!(
                            stdout,
                            MoveTo(x as u16, sy as u16),
                            SetForegroundColor(dot_fg),
                            Print('·'),
                        )?;
                        x += 2;
                    }

                    if x < sw {
                        let max_name = sw.saturating_sub(x + 1);
                        let display: String = if visible_width(&node.name) > max_name {
                            let cut = truncate_visible(&node.name, max_name.saturating_sub(3));
                            format!("{cut}...")
                        } else {
                            node.name.clone()
                        };
                        let fg = if !use_color {
                            theme.editor.sidebar_selected.to_crossterm()
                        } else if is_open {
                            theme.editor.sidebar_current.to_crossterm()
                        } else if is_selected {
                            theme.editor.sidebar_selected.to_crossterm()
                        } else if node.is_dir {
                            theme.editor.sidebar_dir.to_crossterm()
                        } else {
                            theme.editor.sidebar_file.to_crossterm()
                        };
                        queue!(
                            stdout,
                            SetForegroundColor(fg),
                            MoveTo(x as u16, sy as u16),
                            Print(&display),
                        )?;

                        // Git status symbol after the name
                        if !node.is_dir {
                            if let Some(&code) = git_map.get(&node.path) {
                                let gfg = match code {
                                    'A' | 'C' => theme.shell.git_added.to_crossterm(),
                                    'D' => theme.shell.git_deleted.to_crossterm(),
                                    '?' => theme.shell.git_untracked.to_crossterm(),
                                    'U' => theme.shell.git_conflict.to_crossterm(),
                                    _ => theme.shell.git_modified.to_crossterm(),
                                };
                                let sx = x + visible_width(&display) + 1;
                                if sx < sw {
                                    queue!(
                                        stdout,
                                        SetForegroundColor(gfg),
                                        MoveTo(sx as u16, sy as u16),
                                        Print(code),
                                    )?;
                                }
                            }
                        }
                    }
                }
            }

            if let Some(ts) = vscroll_thumb_start {
                let in_thumb = i >= ts && i < ts + vscroll_thumb_height;
                let ch = if in_thumb { '█' } else { '░' };
                queue!(
                    stdout,
                    MoveTo(sb_col as u16, sy as u16),
                    if in_thumb {
                        SetForegroundColor(theme.editor.scrollbar_thumb.to_crossterm())
                    } else {
                        SetForegroundColor(theme.editor.scrollbar.to_crossterm())
                    },
                    Print(ch),
                )?;
            }

            queue!(
                stdout,
                ResetColor,
                MoveTo(sw as u16, sy as u16),
                SetForegroundColor(theme.editor.border.to_crossterm()),
                Print('│'),
                ResetColor,
            )?;
        }

        self.sidebar.last_paint_sig = Some(sig);
        Ok(())
    }

    pub(crate) fn render_terminal_panel(
        &self,
        stdout: &mut impl std::io::Write,
    ) -> std::io::Result<()> {
        let theme = self.theme();
        let use_color = self.use_color();
        let (btop, bleft, bright, bbottom) = self.terminal_box();
        let panel_top = btop + 1;
        let (content_cols, content_h) = self.terminal_content_size();
        let cols = self.term_w;
        let sb_col = cols.saturating_sub(1);

        // Rect-box frame: teal when focused, dim when not; the plain theme
        // already maps both to the terminal default when color is off.
        let border_fg = if self.focus == Focus::Terminal {
            theme.shell.separator.to_crossterm()
        } else {
            theme.editor.run_header_unfocused_fg.to_crossterm()
        };
        let title_fg = if self.focus == Focus::Terminal {
            theme.editor.run_header_fg.to_crossterm()
        } else {
            theme.editor.run_header_unfocused_fg.to_crossterm()
        };
        let box_title = if let Some(ref term) = self.terminal {
            format!(" {} ", term.title)
        } else {
            format!(" {} ", t!("editor.panel_terminal"))
        };
        let inner_w = bright.saturating_sub(bleft + 1);
        let mut title_chars: String = box_title.chars().take(inner_w).collect();
        while title_chars.chars().count() < inner_w {
            title_chars.push('\u{2500}');
        }
        queue!(
            stdout,
            MoveTo(bleft as u16, btop as u16),
            SetForegroundColor(border_fg),
            Print('\u{250C}'),
            SetForegroundColor(title_fg),
            Print(&title_chars),
            SetForegroundColor(border_fg),
            Print('\u{2510}'),
            ResetColor,
            Clear(ClearType::UntilNewLine),
        )?;
        // Bottom border (drawn now so content rows can't overrun it).
        queue!(
            stdout,
            MoveTo(bleft as u16, bbottom as u16),
            SetForegroundColor(border_fg),
            Print('\u{2514}'),
            Print("\u{2500}".repeat(inner_w)),
            Print('\u{2518}'),
            ResetColor,
            Clear(ClearType::UntilNewLine),
        )?;

        if let Some(ref term) = self.terminal {
            let total = term.total_lines();
            let scroll = self.sv.run.min(total.saturating_sub(1));
            let scroll_x = self.sv.terminal_scroll_x;

            // Cursor screen position (alt-aware: grid-relative on the
            // alternate screen, scrollback-relative otherwise).
            let cursor_abs_y = term.cursor_abs_y();

            // Scrollbar (outside the box, shares the content rows)
            let vscroll_thumb_height;
            let vscroll_thumb_start;
            if total > content_h {
                vscroll_thumb_height = (content_h * content_h / total).max(1);
                let max_scroll = total - content_h;
                vscroll_thumb_start = max_scroll.checked_div(1).map_or(0, |_| {
                    scroll * (content_h - vscroll_thumb_height) / max_scroll
                });
            } else {
                vscroll_thumb_height = 0;
                vscroll_thumb_start = 0;
            }

            let selection_range = term.selection_range();

            for i in 0..content_h {
                let row = panel_top + i;
                let line_idx = scroll + i;

                // Transparent passthrough: clear the row WITHOUT painting any
                // background, so the embedded ntc shell inherits the user's
                // own terminal colors exactly like the standalone shell.
                // Side walls of the rect box frame the content.
                queue!(
                    stdout,
                    MoveTo((bleft + 1) as u16, row as u16),
                    ResetColor,
                    Clear(ClearType::UntilNewLine),
                )?;
                queue!(
                    stdout,
                    MoveTo(bleft as u16, row as u16),
                    SetForegroundColor(border_fg),
                    Print('\u{2502}'),
                    MoveTo(bright as u16, row as u16),
                    Print('\u{2502}'),
                    ResetColor,
                )?;

                // Check if this line has any selection cells
                let sel_on_line = selection_range
                    .map(|((sy, _), (ey, _))| line_idx >= sy && line_idx <= ey)
                    .unwrap_or(false);

                if line_idx < total {
                    let line = term.get_line(line_idx);
                    let mut last_fg: Option<(u8, u8, u8)> = None;
                    let mut last_bg: Option<(u8, u8, u8)> = None;
                    let mut last_rev = false;
                    let mut last_bold = false;
                    let mut need_move = true;
                    let is_cursor_line =
                        term.cursor_visible && !term.app_cursor_hidden && line_idx == cursor_abs_y;

                    let sel_start = selection_range.map(|r| r.0);
                    let sel_end = selection_range.map(|r| r.1);

                    let max_cells = content_cols;
                    let content_x0 = bleft + 1;
                    for (x, (ci, cell)) in
                        (content_x0..).zip(line.iter().enumerate().skip(scroll_x).take(max_cells))
                    {
                        let in_sel = sel_on_line
                            && sel_start
                                .zip(sel_end)
                                .map(|((sy, sx), (ey, ex))| {
                                    if line_idx == sy && line_idx == ey {
                                        ci >= sx && ci < ex
                                    } else if line_idx == sy {
                                        ci >= sx
                                    } else if line_idx == ey {
                                        ci < ex
                                    } else {
                                        true
                                    }
                                })
                                .unwrap_or(false);

                        let is_cursor = is_cursor_line && ci == term.cursor_x;
                        // Cursor and passthrough-selection use reverse video
                        // so they stay visible on any background. Explicitly
                        // colored selections keep the classic fg/bg swap.
                        let (fg, bg, rev) = if !use_color {
                            // Colour off: drop the child program's palette and
                            // keep only the reverse-video cursor/selection
                            // markers.
                            (None, None, is_cursor || in_sel)
                        } else if is_cursor {
                            (cell.fg, cell.bg, true)
                        } else if in_sel {
                            match (cell.fg, cell.bg) {
                                (None, None) => (None, None, true),
                                (fg, bg) => (bg, fg, false),
                            }
                        } else {
                            (cell.fg, cell.bg, false)
                        };

                        let bold = cell.bold && !is_cursor;
                        if need_move
                            || fg != last_fg
                            || bg != last_bg
                            || rev != last_rev
                            || bold != last_bold
                        {
                            queue!(stdout, MoveTo(x as u16, row as u16))?;
                            if rev != last_rev {
                                if rev {
                                    queue!(stdout, SetAttribute(Attribute::Reverse))?;
                                } else {
                                    queue!(stdout, SetAttribute(Attribute::NoReverse))?;
                                }
                                last_rev = rev;
                            }
                            if bold != last_bold {
                                if bold {
                                    queue!(stdout, SetAttribute(Attribute::Bold))?;
                                } else {
                                    queue!(stdout, SetAttribute(Attribute::NoBold))?;
                                }
                                last_bold = bold;
                            }
                            if fg != last_fg {
                                match fg {
                                    Some((r, g, b)) => queue!(
                                        stdout,
                                        SetForegroundColor(CxColor::Rgb { r, g, b })
                                    )?,
                                    None => queue!(stdout, SetForegroundColor(CxColor::Reset))?,
                                }
                                last_fg = fg;
                            }
                            if bg != last_bg {
                                match bg {
                                    Some((r, g, b)) => queue!(
                                        stdout,
                                        SetBackgroundColor(CxColor::Rgb { r, g, b })
                                    )?,
                                    None => queue!(stdout, SetBackgroundColor(CxColor::Reset))?,
                                }
                                last_bg = bg;
                            }
                            need_move = false;
                        }
                        let ch = if cell.ch == '\0' { ' ' } else { cell.ch };
                        queue!(stdout, Print(if is_cursor { ' ' } else { ch }))?;
                    }
                    if last_rev {
                        queue!(stdout, SetAttribute(Attribute::NoReverse))?;
                    }
                    if last_bold {
                        queue!(stdout, SetAttribute(Attribute::NoBold))?;
                    }

                    // Left overflow indicator (passthrough colors)
                    if scroll_x > 0 && line_idx < total {
                        queue!(
                            stdout,
                            MoveTo(content_x0 as u16, row as u16),
                            ResetColor,
                            Print('\u{2039}'),
                        )?;
                    }

                    // Right overflow indicator (passthrough colors)
                    // Every grid row is padded to the PTY width, so `len()`
                    // is always the full width and would flag *every* row as
                    // overflowing. Only real text past the right edge counts.
                    let content_extent = line
                        .iter()
                        .rposition(|c| c.ch != '\0' && c.ch != ' ')
                        .map(|p| p + 1)
                        .unwrap_or(0);
                    if line_idx < total && content_extent > scroll_x + max_cells {
                        queue!(
                            stdout,
                            MoveTo((content_x0 + max_cells - 1) as u16, row as u16),
                            ResetColor,
                            Print('\u{203A}'),
                        )?;
                    }
                }

                // Render scrollbar on right edge
                if vscroll_thumb_height > 0 {
                    let in_thumb =
                        i >= vscroll_thumb_start && i < vscroll_thumb_start + vscroll_thumb_height;
                    let ch = if in_thumb { '\u{2588}' } else { '\u{2591}' };
                    queue!(
                        stdout,
                        MoveTo(sb_col as u16, row as u16),
                        ResetColor,
                        SetForegroundColor(if in_thumb {
                            theme.editor.scrollbar_thumb.to_crossterm()
                        } else {
                            theme.editor.scrollbar.to_crossterm()
                        }),
                        Print(ch),
                        ResetColor,
                    )?;
                }
            }
            queue!(stdout, ResetColor)?;
        }

        Ok(())
    }
}
