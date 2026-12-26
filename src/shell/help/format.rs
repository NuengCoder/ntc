//! Shared formatting primitives for help sections.
//!
//! Two conventions keep a help page readable:
//!
//! - a **real** line — a usage row or an example command — starts with `- `,
//!   so the reader can tell it apart from the explanatory text around it;
//! - every **explanation** (the `## …` half of a usage row, the `# …` comment
//!   of an example, and the note blocks) is painted with the theme's muted
//!   role, so the commands stand out and the prose recedes.

use crate::t;
use crate::utils::theme::style::ThemeColorize;

/// Print one command section: header, usage rows, notes, then examples.
pub(crate) fn print_section(
    title: &str,
    usage_keys: &[&str],
    note_keys: &[&str],
    example_keys: &[&str],
) {
    section_header(title);
    for key in usage_keys {
        usage(key);
    }
    for key in note_keys {
        usable_note(key);
    }
    if !example_keys.is_empty() {
        outln!("{}", t!("help.examples_header").green());
        for key in example_keys {
            example_row(key);
        }
    }
}

/// Separate two help sections without changing row spacing inside either one.
pub(crate) fn section_gap() {
    outln!();
    outln!();
}

pub(crate) fn section_header(key: &str) {
    let theme = crate::utils::theme::ThemeManager::current();
    let title = t!(key);
    // Section headings are single layout rows. A translated title with a
    // trailing line break must not create an extra blank row.
    let title = title.trim_end_matches(['\r', '\n']);
    outln!(
        "{}",
        theme
            .shell
            .paint_bold(crate::utils::theme::ShellRole::HelpHeader, title)
    );
}

pub(crate) fn usage(key: &str) {
    let val = t!(key);
    if let Some(pos) = val.find(" ## ") {
        let (head, desc) = (&val[..pos], &val[pos + 4..]);
        let head_len = head.chars().count();
        let desc_len = desc.chars().count();
        if head_len <= USAGE_COLUMN && 40 + desc_len <= BODY_WIDTH {
            outln!("  - {:<36} {}", head, desc.dimmed());
        } else if 5 + head_len + desc_len <= BODY_WIDTH {
            // A long command still fits on one line with a single space, so it
            // keeps the description beside it instead of doubling the height.
            outln!("  - {} {}", head, desc.dimmed());
        } else {
            // A long usage line would push the description so far right that the
            // two read as one sentence, so keep the description on its own line.
            outln!("  - {}", head);
            for row in wrap(desc, BODY_WIDTH, "      ") {
                outln!("{}", row.dimmed());
            }
        }
    } else {
        outln!("  - {}", val);
    }
}

/// Width of the usage column in `usage()` and `example_row()`.
const USAGE_COLUMN: usize = 36;

/// Widest help body line. Longer text wraps so a note never runs off the screen.
const BODY_WIDTH: usize = 78;

/// Shortest first line that still counts as a subheading, in characters.
const HEADING_MAX: usize = 28;

pub(crate) fn example_row(key: &str) {
    let val = t!(key);
    if let Some(pos) = val.find(" ## ") {
        let (head, desc) = (&val[..pos], &val[pos + 4..]);
        let head_len = head.chars().count();
        let comment = format!("# {}", desc);
        if head_len <= USAGE_COLUMN && 44 + desc.chars().count() <= BODY_WIDTH {
            outln!("    - {:<36} {}", head, comment.dimmed());
        } else if 8 + head_len + comment.chars().count() <= BODY_WIDTH {
            outln!("    - {} {}", head, comment.dimmed());
        } else {
            // A long command would push the comment out of view, so put the
            // command on its own line and wrap the comment under it.
            outln!("    - {}", head);
            for row in wrap(&comment, BODY_WIDTH, "      ") {
                outln!("{}", row.dimmed());
            }
        }
    } else {
        outln!("    - {}", val);
    }
}

/// Print a note or a note block.
///
/// A value with several lines gets a subheading from its first line (when that
/// line is short) and one indented row per remaining line. Everything wraps at
/// [`BODY_WIDTH`] so no note becomes one long line. Notes are prose, so they
/// use the muted role and carry no `- ` marker.
pub(crate) fn usable_note(key: &str) {
    let val = t!(key);
    let mut lines = val.lines();
    let Some(first) = lines.find(|line| !line.trim().is_empty()) else {
        return;
    };
    let rest: Vec<&str> = lines.collect();
    let heading = (!rest.is_empty() && first.chars().count() <= HEADING_MAX)
        || (rest.is_empty() && is_label(first));
    if heading {
        outln!("  {}", first.trim().green());
    } else {
        // A row that already carries an indent is a sub-row of the note above it.
        let depth = if first.starts_with(' ') { "    " } else { "  " };
        for line in wrap(first, BODY_WIDTH, depth) {
            outln!("{}", line.dimmed());
        }
    }
    for line in rest {
        if line.trim().is_empty() {
            continue;
        }
        for row in wrap(line.trim(), BODY_WIDTH, "    ") {
            outln!("{}", row.dimmed());
        }
    }
}

/// Print a translated note one existing line at a time, skipping blank lines.
///
/// For custom sections that print prose verbatim rather than through
/// [`usable_note`]'s wrapping and subheading rules.
pub(crate) fn note_lines(key: &str) {
    for line in t!(key).lines() {
        if line.trim().is_empty() {
            continue;
        }
        outln!("{}", line.dimmed());
    }
}

/// A short label such as `CONVERSIONS` or `WHY \n?`: ASCII only, no lowercase.
fn is_label(text: &str) -> bool {
    let text = text.trim();
    !text.is_empty()
        && text.chars().count() <= HEADING_MAX
        && text.chars().all(|c| c.is_ascii() && !c.is_ascii_lowercase())
}

/// Split `text` on spaces into lines of at most `width` characters. Every line
/// starts with `indent`; continuation lines repeat the indent.
fn wrap(text: &str, width: usize, indent: &str) -> Vec<String> {
    let avail = width.saturating_sub(indent.chars().count()).max(10);
    let mut out = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        // CJK and other scripts may have no spaces; break a long word by characters.
        if word.chars().count() > avail {
            if !line.is_empty() {
                out.push(format!("{}{}", indent, line));
                line.clear();
            }
            for chunk in word.chars().collect::<Vec<_>>().chunks(avail) {
                out.push(format!("{}{}", indent, chunk.iter().collect::<String>()));
            }
            continue;
        }
        let extra = if line.is_empty() { 0 } else { 1 };
        if !line.is_empty() && line.chars().count() + extra + word.chars().count() > avail {
            out.push(format!("{}{}", indent, line));
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if line.is_empty() && !out.is_empty() {
        return out;
    }
    out.push(format!("{}{}", indent, line));
    out
}

#[cfg(test)]
mod tests {
    use super::wrap;

    #[test]
    fn wrap_keeps_short_text_on_one_line() {
        assert_eq!(wrap("short note", 40, "  "), vec!["  short note"]);
    }

    #[test]
    fn wrap_breaks_a_word_without_spaces() {
        let text = "这是一个很长的中文段落没有空格需要在字符之间换行才能放进宽度之内";
        let rows = wrap(text, 20, "  ");
        assert!(rows.len() > 1);
        for row in &rows {
            assert!(row.chars().count() <= 20, "row too long: {row}");
        }
        let joined: String = rows.iter().map(|r| r.trim()).collect();
        assert_eq!(joined, text);
    }

    #[test]
    fn wrap_splits_long_text_inside_the_width() {
        let text = "one two three four five six seven eight nine ten eleven";
        let rows = wrap(text, 20, "  ");
        assert!(rows.len() > 1);
        for row in &rows {
            assert!(row.chars().count() <= 20, "row too long: {row}");
            assert!(row.starts_with("  "));
        }
        let joined: String = rows
            .iter()
            .map(|r| r.trim())
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(joined, text);
    }
}
