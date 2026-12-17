use crate::shell::commands::builtin::nfe::nfe::state::{FileEntry, NfeState};
use crate::utils::ansi_text::visible_width;
use anyhow::Result;
use std::io::{stdout, Write};

/// Minimal single-line editor for the file-operation prompts: keeps the
/// caret byte offset at a char boundary and edits around it.
struct LineInput {
    buf: String,
    caret: usize,
}

impl LineInput {
    fn new(initial: &str) -> Self {
        LineInput {
            buf: initial.to_string(),
            caret: initial.len(),
        }
    }

    /// Caret byte offset, clamped to the buffer and a char boundary.
    fn pos(&self) -> usize {
        let mut p = self.caret.min(self.buf.len());
        while p > 0 && !self.buf.is_char_boundary(p) {
            p -= 1;
        }
        p
    }

    fn insert(&mut self, c: char) {
        let pos = self.pos();
        self.buf.insert(pos, c);
        self.caret = pos + c.len_utf8();
    }

    fn backspace(&mut self) {
        let pos = self.pos();
        if pos == 0 {
            return;
        }
        let mut prev = pos - 1;
        while prev > 0 && !self.buf.is_char_boundary(prev) {
            prev -= 1;
        }
        self.buf.replace_range(prev..pos, "");
        self.caret = prev;
    }

    fn delete(&mut self) {
        let pos = self.pos();
        if pos >= self.buf.len() {
            return;
        }
        let mut next = pos + 1;
        while next < self.buf.len() && !self.buf.is_char_boundary(next) {
            next += 1;
        }
        self.buf.replace_range(pos..next, "");
        self.caret = pos;
    }

    fn move_left(&mut self) {
        let pos = self.pos();
        if pos == 0 {
            return;
        }
        let mut prev = pos - 1;
        while prev > 0 && !self.buf.is_char_boundary(prev) {
            prev -= 1;
        }
        self.caret = prev;
    }

    fn move_right(&mut self) {
        let pos = self.pos();
        if pos >= self.buf.len() {
            return;
        }
        let mut next = pos + 1;
        while next < self.buf.len() && !self.buf.is_char_boundary(next) {
            next += 1;
        }
        self.caret = next;
    }

    fn home(&mut self) {
        self.caret = 0;
    }

    fn end(&mut self) {
        self.caret = self.buf.len();
    }
}

/// Paint one editable prompt line (`label` + `buf`) on the status row with
/// a visible caret, without ever wrapping it.
///
/// The caret is an inverted cell on the character under it, or an inverted
/// blank at the end of the line — the same convention the `g:` prompt and
/// the filter/find boxes use (the terminal's own cursor stays hidden in the
/// TUI). Padding by *display* width (not char count) keeps CJK filenames —
/// where one character is two columns wide — from exceeding the terminal
/// width, which made the terminal wrap and repaint the prompt indefinitely.
/// Clearing the line also removes leftovers when the text shrinks.
#[allow(clippy::too_many_arguments)]
fn draw_input_prompt(
    out: &mut impl Write,
    term_w: usize,
    term_h: usize,
    label: &str,
    buf: &str,
    caret: usize,
    bg: crossterm::style::Color,
    fg: crossterm::style::Color,
) -> Result<()> {
    use crossterm::cursor::MoveTo;
    use crossterm::queue;
    use crossterm::style::{
        Attribute, Print, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor,
    };
    use crossterm::terminal::{Clear, ClearType};

    let width = term_w.max(1);
    let caret = caret.min(buf.len());
    let before = format!("{}{}", label, &buf[..caret]);
    let after = &buf[caret..];
    let caret_byte = before.len();
    let caret_col = visible_width(&before);
    let total = caret_col + visible_width(after);
    // When the line is too long for the row, keep the tail: that is where
    // the caret and the freshly typed name live.
    let skip = total.saturating_sub(width);

    let status_row = term_h.saturating_sub(1);
    queue!(
        out,
        MoveTo(0, status_row as u16),
        Clear(ClearType::CurrentLine),
        SetBackgroundColor(bg),
        SetForegroundColor(fg),
    )?;

    let full = format!("{}{}", before, after);
    let mut col = 0usize;
    let mut drawn_caret = false;
    for (byte_idx, ch) in full.char_indices() {
        let w = crate::shell::commands::builtin::ne::editor::char_col_width(ch).max(1);
        // Skip everything that scrolls off the left edge, including a wide
        // character that only half fits there.
        if col < skip {
            col += w;
            continue;
        }
        if col + w - skip > width {
            break;
        }
        if !drawn_caret && byte_idx >= caret_byte {
            queue!(
                out,
                SetAttribute(Attribute::Reverse),
                Print(ch),
                SetAttribute(Attribute::NoReverse),
            )?;
            drawn_caret = true;
        } else {
            queue!(out, Print(ch))?;
        }
        col += w;
    }
    // Caret at the end of the line (or past the visible tail): an inverted
    // blank marks it.
    if !drawn_caret && caret_byte == full.len() && caret_col >= skip {
        let dcol = col.saturating_sub(skip);
        if dcol < width {
            queue!(
                out,
                MoveTo(dcol as u16, status_row as u16),
                SetAttribute(Attribute::Reverse),
                Print(' '),
                SetAttribute(Attribute::NoReverse),
            )?;
            col += 1;
        }
    }
    let drawn = col.saturating_sub(skip);
    if drawn < width {
        queue!(out, Print(" ".repeat(width - drawn)))?;
    }
    queue!(out, ResetColor)?;
    out.flush()?;
    Ok(())
}

pub fn rename_entry(state: &mut NfeState, entry: &FileEntry) -> Result<()> {
    use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
    use std::time::Duration;

    let bg = crossterm::style::Color::Rgb {
        r: 40,
        g: 40,
        b: 60,
    };
    let fg = crossterm::style::Color::Rgb {
        r: 220,
        g: 220,
        b: 240,
    };
    let label = format!(" Rename '{}' to: ", entry.name);
    let mut input = LineInput::new(&entry.name);

    loop {
        draw_input_prompt(
            &mut stdout(),
            state.term_w,
            state.term_h,
            &label,
            &input.buf,
            input.pos(),
            bg,
            fg,
        )?;

        if !event::poll(Duration::from_millis(100))? {
            continue;
        }

        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                KeyCode::Esc => {
                    state.set_status("Rename cancelled".to_string());
                    break;
                }
                KeyCode::Enter => {
                    let new_name = input.buf.clone();
                    if new_name.is_empty() {
                        state.set_status("Rename cancelled".to_string());
                        break;
                    }
                    let new_path = entry.path.with_file_name(&new_name);
                    if new_path.exists() {
                        state.set_status("Target already exists".to_string());
                        break;
                    }
                    match std::fs::rename(&entry.path, &new_path) {
                        Ok(_) => {
                            state.set_status(format!("Renamed to '{}'", new_name));
                            state.reload();
                        }
                        Err(e) => {
                            state.set_status(format!("Rename failed: {}", e));
                        }
                    }
                    break;
                }
                KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    input.insert(c);
                }
                KeyCode::Backspace => input.backspace(),
                KeyCode::Delete => input.delete(),
                KeyCode::Left => input.move_left(),
                KeyCode::Right => input.move_right(),
                KeyCode::Home => input.home(),
                KeyCode::End => input.end(),
                _ => {}
            },
            _ => {}
        }
    }

    Ok(())
}

pub fn delete_entry(state: &mut NfeState, entry: &FileEntry) -> Result<()> {
    use crossterm::event::{self, Event, KeyCode, KeyEventKind};
    use std::time::Duration;

    let mut confirmed = false;

    let prompt = format!(" Delete '{}'? (y/N): ", entry.name);
    draw_input_prompt(
        &mut stdout(),
        state.term_w,
        state.term_h,
        &prompt,
        "",
        0,
        crossterm::style::Color::Rgb {
            r: 80,
            g: 30,
            b: 30,
        },
        crossterm::style::Color::Rgb {
            r: 255,
            g: 150,
            b: 150,
        },
    )?;

    loop {
        if !event::poll(Duration::from_millis(100))? {
            continue;
        }

        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => {
                    state.set_status("Delete cancelled".to_string());
                    break;
                }
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    confirmed = true;
                    break;
                }
                _ => {}
            },
            _ => {}
        }
    }

    if confirmed {
        let result = if entry.is_dir {
            std::fs::remove_dir_all(&entry.path)
        } else {
            std::fs::remove_file(&entry.path)
        };

        match result {
            Ok(_) => {
                state.set_status(format!("Deleted '{}'", entry.name));
                state.reload();
            }
            Err(e) => {
                state.set_status(format!("Delete failed: {}", e));
            }
        }
    }

    Ok(())
}

pub fn create_file(state: &mut NfeState) -> Result<()> {
    use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
    use std::time::Duration;

    let bg = crossterm::style::Color::Rgb {
        r: 40,
        g: 60,
        b: 40,
    };
    let fg = crossterm::style::Color::Rgb {
        r: 150,
        g: 255,
        b: 150,
    };
    let mut input = LineInput::new("");

    loop {
        draw_input_prompt(
            &mut stdout(),
            state.term_w,
            state.term_h,
            " New file: ",
            &input.buf,
            input.pos(),
            bg,
            fg,
        )?;

        if !event::poll(Duration::from_millis(100))? {
            continue;
        }

        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                KeyCode::Esc => {
                    state.set_status("Cancelled".to_string());
                    break;
                }
                KeyCode::Enter if !input.buf.is_empty() => {
                    let name = input.buf.clone();
                    let new_path = state.current_dir.join(&name);
                    if new_path.exists() {
                        state.set_status("File already exists".to_string());
                        break;
                    }
                    match std::fs::write(&new_path, "") {
                        Ok(_) => {
                            state.set_status(format!("Created '{}'", name));
                            state.reload();
                        }
                        Err(e) => {
                            state.set_status(format!("Create failed: {}", e));
                        }
                    }
                    break;
                }
                KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    input.insert(c);
                }
                KeyCode::Backspace => input.backspace(),
                KeyCode::Delete => input.delete(),
                KeyCode::Left => input.move_left(),
                KeyCode::Right => input.move_right(),
                KeyCode::Home => input.home(),
                KeyCode::End => input.end(),
                _ => {}
            },
            _ => {}
        }
    }

    Ok(())
}

pub fn create_dir(state: &mut NfeState) -> Result<()> {
    use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
    use std::time::Duration;

    let bg = crossterm::style::Color::Rgb {
        r: 40,
        g: 60,
        b: 40,
    };
    let fg = crossterm::style::Color::Rgb {
        r: 150,
        g: 255,
        b: 150,
    };
    let mut input = LineInput::new("");

    loop {
        draw_input_prompt(
            &mut stdout(),
            state.term_w,
            state.term_h,
            " New directory: ",
            &input.buf,
            input.pos(),
            bg,
            fg,
        )?;

        if !event::poll(Duration::from_millis(100))? {
            continue;
        }

        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                KeyCode::Esc => {
                    state.set_status("Cancelled".to_string());
                    break;
                }
                KeyCode::Enter if !input.buf.is_empty() => {
                    let name = input.buf.clone();
                    let new_path = state.current_dir.join(&name);
                    if new_path.exists() {
                        state.set_status("Directory already exists".to_string());
                        break;
                    }
                    match std::fs::create_dir(&new_path) {
                        Ok(_) => {
                            state.set_status(format!("Created directory '{}'", name));
                            state.reload();
                        }
                        Err(e) => {
                            state.set_status(format!("Create failed: {}", e));
                        }
                    }
                    break;
                }
                KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    input.insert(c);
                }
                KeyCode::Backspace => input.backspace(),
                KeyCode::Delete => input.delete(),
                KeyCode::Left => input.move_left(),
                KeyCode::Right => input.move_right(),
                KeyCode::Home => input.home(),
                KeyCode::End => input.end(),
                _ => {}
            },
            _ => {}
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_input_edits_around_the_caret() {
        let mut input = LineInput::new("abc");
        input.insert('d');
        assert_eq!(input.buf, "abcd");
        input.home();
        input.insert('X');
        assert_eq!(input.buf, "Xabcd");
        assert_eq!(input.pos(), 1);
        input.delete();
        assert_eq!(input.buf, "Xbcd");
        input.move_right();
        input.backspace();
        assert_eq!(input.buf, "Xcd");
        assert_eq!(input.pos(), 1);
        input.end();
        input.backspace();
        assert_eq!(input.buf, "Xc");
        assert_eq!(input.pos(), 2);
    }

    #[test]
    fn prompt_paints_exactly_one_caret() {
        use crossterm::style::Color;
        // Caret at the end: an inverted blank right after the buffer.
        let mut out: Vec<u8> = Vec::new();
        draw_input_prompt(&mut out, 60, 10, " New file: ", "abc", 3, Color::Reset, Color::Reset)
            .unwrap();
        let text = String::from_utf8_lossy(&out);
        assert_eq!(text.matches("\x1b[7m").count(), 1, "{text:?}");
        let after = text.split("\x1b[7m").nth(1).unwrap_or("");
        assert!(after.starts_with(' '), "caret should be a blank: {text:?}");

        // Mid-buffer caret inverts the character under it.
        let mut out: Vec<u8> = Vec::new();
        draw_input_prompt(&mut out, 60, 10, " New file: ", "abc", 1, Color::Reset, Color::Reset)
            .unwrap();
        let text = String::from_utf8_lossy(&out);
        assert_eq!(text.matches("\x1b[7m").count(), 1, "{text:?}");
        let after = text.split("\x1b[7m").nth(1).unwrap_or("");
        assert!(after.starts_with('b'), "caret should sit on 'b': {text:?}");
    }

    #[test]
    fn line_input_handles_multibyte_chars() {
        let mut input = LineInput::new("日本");
        input.backspace();
        assert_eq!(input.buf, "日");
        assert_eq!(input.pos(), 3);
        input.home();
        assert_eq!(input.pos(), 0);
        // Delete removes the whole 3-byte character at the caret.
        input.delete();
        assert_eq!(input.buf, "");
        // Move right walks whole characters, never mid-byte.
        let mut input = LineInput::new("日本");
        input.home();
        input.move_right();
        assert_eq!(input.pos(), 3);
        input.insert('x');
        assert_eq!(input.buf, "日x本");
    }
}
