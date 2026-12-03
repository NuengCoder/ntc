// src/shell/commands/trim.rs
//! `head`, `tail`, `betw` — line-window filters for the ntc shell.
//!
//! Each reads its lines from an explicit file argument (which wins) or from
//! piped / redirected input, then prints a slice:
//!
//!   head [N] [file]    first N lines         (N defaults to 10)
//!   tail [N] [file]    last N lines          (N defaults to 10)
//!   betw A[:B] [file]  line A, or lines A..B inclusive (1-based)
//!
//! `betw` endpoints accept line numbers, percentages (`10p`) and the
//! first/last/mid aliases: `f|s|h`, `l|g|e`, `m`, `fm|mf`, `ml|lm`,
//! `ffm`, `llm`, `fml` and `lmf`.
//!
//! Output is plain — no line numbers, no header — so the commands compose in
//! pipelines; the pipeline capture path strips any ANSI when redirected.

use crate::output::{print_error, read_file_as_string, slice_numbered_lines, FileLineRange};
use crate::shell::stdin;
use crate::t;
use anyhow::Result;
use std::path::Path;

/// Default line count for a bare `head` / `tail` (matches the Unix tools).
const DEFAULT_COUNT: usize = 10;

/// Which line window a command prints.
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Head,
    Tail,
    Betw,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Head => "head",
            Kind::Tail => "tail",
            Kind::Betw => "betw",
        }
    }

    fn usage_key(self) -> &'static str {
        match self {
            Kind::Head => "misc.head.usage",
            Kind::Tail => "misc.tail.usage",
            Kind::Betw => "misc.betw.usage",
        }
    }
}

/// One resolved-by-line-count `betw` endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BetwBound {
    /// An explicit, 1-based line number.
    Line(usize),
    /// A position in thousandths of the line count (`500` = 50%).
    Permille(u32),
}

impl BetwBound {
    fn resolve(self, total: usize) -> usize {
        match self {
            BetwBound::Line(n) => n,
            BetwBound::Permille(_) if total == 0 => 1,
            BetwBound::Permille(pm) => {
                let numerator = pm as usize * total;
                let resolved = numerator.div_ceil(1000);
                resolved.clamp(1, total)
            }
        }
    }
}

/// A `betw` range before it is resolved against the file's line count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BetwSpec {
    start: BetwBound,
    /// `None` for the single-endpoint form (`betw A`).
    end: Option<BetwBound>,
    raw: String,
}

impl BetwSpec {
    fn raw(&self) -> &str {
        &self.raw
    }

    /// Resolve both endpoints to integer line numbers. A reversed range is an
    /// error; an endpoint beyond EOF is left for the slicer to handle.
    fn resolve(&self, total: usize) -> std::result::Result<FileLineRange, ()> {
        let start = self.start.resolve(total);
        let end = self.end.unwrap_or(self.start).resolve(total);
        if start == 0 || end == 0 || start > end {
            return Err(());
        }
        Ok(FileLineRange::Between(start, end))
    }
}

/// A parsed line window: already concrete for `head`/`tail`, deferred for
/// `betw` because its aliases need the total line count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Window {
    Lines(FileLineRange),
    Betw(BetwSpec),
}

impl Window {
    fn resolve(&self, total: usize) -> std::result::Result<FileLineRange, ()> {
        match self {
            Window::Lines(range) => Ok(*range),
            Window::Betw(spec) => spec.resolve(total),
        }
    }
}

/// Parse one `betw` endpoint. Case-insensitive; `p` values are whole
/// percentages from 1 to 100.
fn parse_betw_bound(raw: &str) -> Option<BetwBound> {
    let value = raw.trim();
    if value.is_empty() {
        return None;
    }
    if let Ok(n) = value.parse::<usize>() {
        return (n > 0).then_some(BetwBound::Line(n));
    }
    if let Some(pct) = value.strip_suffix('p').or_else(|| value.strip_suffix('P')) {
        let pct: u32 = pct.trim().parse().ok()?;
        return (1..=100)
            .contains(&pct)
            .then_some(BetwBound::Permille(pct * 10));
    }
    let bound = match value.to_ascii_lowercase().as_str() {
        "f" | "s" | "h" => BetwBound::Line(1),
        "l" | "g" | "e" => BetwBound::Permille(1000),
        "m" => BetwBound::Permille(500),
        "fm" | "mf" => BetwBound::Permille(250),
        "ml" | "lm" => BetwBound::Permille(750),
        "ffm" => BetwBound::Permille(125),
        "llm" => BetwBound::Permille(875),
        "fml" => BetwBound::Permille(625),
        "lmf" => BetwBound::Permille(375),
        _ => return None,
    };
    Some(bound)
}

/// Parse `A` or `A:B` into a line-count-independent [`BetwSpec`].
fn parse_betw_spec(raw: &str) -> Option<BetwSpec> {
    let start = raw.split_once(':').map_or(raw, |(a, _)| a);
    let start = parse_betw_bound(start)?;
    let end = match raw.split_once(':') {
        Some((_, b)) => Some(parse_betw_bound(b)?),
        None => None,
    };
    Some(BetwSpec {
        start,
        end,
        raw: raw.to_string(),
    })
}

/// Why parsing failed; the caller turns each into a localized message.
enum ParseError {
    /// Missing required argument (`betw` with no range).
    Usage,
    /// Malformed `betw A:B` range.
    Range(String),
    /// Unexpected extra or flag-like token.
    BadArg(String),
}

/// Quote-aware whitespace split (double quotes only, mirroring the shell's
/// other arg parsers) so `head 5 "my file.txt"` keeps the path intact.
pub(crate) fn tokenize(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in args.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            c if c.is_whitespace() && !in_quotes => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Parse `[N] [file]` (head/tail) or `A:B [file]` (betw) into a range plus an
/// optional file path. The count/range must come before the file; any token
/// starting with `-` is rejected (there are no flags).
fn invalid_range_key(kind: Kind) -> &'static str {
    if matches!(kind, Kind::Betw) {
        "misc.betw.invalid_range"
    } else {
        "cmd.report.invalid_range"
    }
}

fn parse(kind: Kind, args: &str) -> std::result::Result<(Window, Option<String>), ParseError> {
    let toks = tokenize(args);
    let mut file: Option<String> = None;

    match kind {
        Kind::Head | Kind::Tail => {
            let mut count: Option<usize> = None;
            for tok in toks {
                if count.is_none() && file.is_none() {
                    if let Ok(n) = tok.parse::<usize>() {
                        count = Some(n);
                        continue;
                    }
                }
                if file.is_none() && !tok.starts_with('-') {
                    file = Some(tok);
                } else {
                    return Err(ParseError::BadArg(tok));
                }
            }
            let n = count.unwrap_or(DEFAULT_COUNT);
            let range = if matches!(kind, Kind::Head) {
                FileLineRange::Head(n)
            } else {
                FileLineRange::Tail(n)
            };
            Ok((Window::Lines(range), file))
        }
        Kind::Betw => {
            let mut spec: Option<BetwSpec> = None;
            for tok in toks {
                if spec.is_none() {
                    if tok.starts_with('-') {
                        return Err(ParseError::BadArg(tok));
                    }
                    match parse_betw_spec(&tok) {
                        Some(s) => {
                            spec = Some(s);
                            continue;
                        }
                        None => return Err(ParseError::Range(tok)),
                    }
                }
                if file.is_none() && !tok.starts_with('-') {
                    file = Some(tok);
                } else {
                    return Err(ParseError::BadArg(tok));
                }
            }
            match spec {
                // The concrete slice is produced in `run`, once `total` is known.
                Some(s) => Ok((Window::Betw(s), file)),
                None => Err(ParseError::Usage),
            }
        }
    }
}

/// Shared entry point: parse, read, slice and print.
pub(crate) fn run(kind: Kind, args: &str) -> Result<bool> {
    let (range, file) = match parse(kind, args) {
        Ok(v) => v,
        Err(ParseError::Usage) => {
            print_error(&t!(kind.usage_key()));
            return Ok(false);
        }
        Err(ParseError::Range(v)) => {
            print_error(&t!(invalid_range_key(kind), v));
            println!("{}", t!(kind.usage_key()));
            return Ok(false);
        }
        Err(ParseError::BadArg(v)) => {
            print_error(&t!("misc.window.bad_arg", kind.name(), v));
            println!("{}", t!(kind.usage_key()));
            return Ok(false);
        }
    };

    let text = match read_source(&file) {
        Some(text) => text,
        None => {
            // `read_source` reports a missing file itself; only the
            // no-input-at-all case still needs a message.
            if file.is_none() {
                print_error(&t!("misc.window.no_input", kind.name()));
                println!("{}", t!(kind.usage_key()));
            }
            return Ok(false);
        }
    };

    let lines: Vec<&str> = text.lines().collect();
    let range = match range.resolve(lines.len()) {
        Ok(range) => range,
        Err(()) => {
            let raw = match &range {
                Window::Betw(spec) => spec.raw(),
                Window::Lines(_) => "",
            };
            print_error(&t!(invalid_range_key(kind), raw));
            println!("{}", t!(kind.usage_key()));
            return Ok(false);
        }
    };
    let mut out = String::new();
    for (_, line) in slice_numbered_lines(&lines, Some(range)) {
        out.push_str(line);
        out.push('\n');
    }
    print!("{out}");
    Ok(false)
}

/// Read lines from an explicit file (which wins) or piped/redirected input.
/// Reports a missing file itself; returns `None` on any failure.
pub(crate) fn read_source(file: &Option<String>) -> Option<String> {
    if let Some(path) = file {
        let expanded = crate::utils::paths::expand_path_str(path);
        match read_file_as_string(Path::new(&expanded)) {
            Ok(text) => return Some(text),
            Err(_) => {
                print_error(&t!("cmd.report.file_not_found", path));
                return None;
            }
        }
    }
    stdin::read_to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range_of(kind: Kind, args: &str) -> (FileLineRange, Option<String>) {
        let (window, file) = parse(kind, args).ok().expect("expected parse to succeed");
        match window {
            Window::Lines(range) => (range, file),
            Window::Betw(_) => panic!("expected a concrete line range"),
        }
    }

    fn betw_of(args: &str) -> (BetwSpec, Option<String>) {
        match parse(Kind::Betw, args)
            .ok()
            .expect("expected parse to succeed")
        {
            (Window::Betw(spec), file) => (spec, file),
            (Window::Lines(_), _) => panic!("expected a betw spec"),
        }
    }

    fn betw_range(args: &str, total: usize) -> std::result::Result<FileLineRange, ()> {
        betw_of(args).0.resolve(total)
    }

    #[test]
    fn head_defaults_to_ten_lines() {
        let (r, f) = range_of(Kind::Head, "");
        assert_eq!(r, FileLineRange::Head(DEFAULT_COUNT));
        assert_eq!(r, FileLineRange::Head(10));
        assert!(f.is_none());
    }

    #[test]
    fn head_parses_count_before_file() {
        assert_eq!(range_of(Kind::Head, "5"), (FileLineRange::Head(5), None));
        assert_eq!(
            range_of(Kind::Head, "5 app.log"),
            (FileLineRange::Head(5), Some("app.log".to_string()))
        );
        assert_eq!(range_of(Kind::Head, "0"), (FileLineRange::Head(0), None));
        // A number after the file is not a count — it is an extra argument.
        assert!(matches!(
            parse(Kind::Head, "app.log 3"),
            Err(ParseError::BadArg(_))
        ));
    }

    #[test]
    fn tail_parses_like_head() {
        assert_eq!(range_of(Kind::Tail, "").0, FileLineRange::Tail(10));
        assert_eq!(
            range_of(Kind::Tail, "20 app.log"),
            (FileLineRange::Tail(20), Some("app.log".to_string()))
        );
    }

    #[test]
    fn quoted_file_with_spaces_survives() {
        let (r, f) = range_of(Kind::Head, "5 \"my file.txt\"");
        assert_eq!(r, FileLineRange::Head(5));
        assert_eq!(f, Some("my file.txt".to_string()));
    }

    #[test]
    fn betw_requires_a_valid_range() {
        assert!(matches!(parse(Kind::Betw, ""), Err(ParseError::Usage)));
        assert_eq!(betw_range("3:7", 10).unwrap(), FileLineRange::Between(3, 7));
        assert_eq!(betw_of("3:7 app.log").1, Some("app.log".to_string()));
        assert_eq!(betw_range("5", 10).unwrap(), FileLineRange::Between(5, 5));
        // Malformed or reversed ranges are errors, not filenames.
        assert!(matches!(
            parse(Kind::Betw, "10:"),
            Err(ParseError::Range(_))
        ));
        assert!(matches!(
            parse(Kind::Betw, "a:b"),
            Err(ParseError::Range(_))
        ));
        assert!(betw_range("20:10", 50).is_err());
        assert!(matches!(
            parse(Kind::Betw, "app.log"),
            Err(ParseError::Range(_))
        ));
    }

    #[test]
    fn betw_aliases_and_percentages_resolve() {
        // With eight lines the eighths are all exact integers.
        let expect = |raw: &str, start: usize, end: usize| {
            assert_eq!(
                betw_range(raw, 8).unwrap(),
                FileLineRange::Between(start, end),
                "{raw}"
            );
        };
        expect("f", 1, 1);
        expect("s", 1, 1);
        expect("h", 1, 1);
        expect("l", 8, 8);
        expect("g", 8, 8);
        expect("e", 8, 8);
        expect("m", 4, 4);
        expect("fm", 2, 2);
        expect("mf", 2, 2);
        expect("ml", 6, 6);
        expect("lm", 6, 6);
        expect("ffm", 1, 1);
        expect("llm", 7, 7);
        expect("fml", 5, 5);
        expect("lmf", 3, 3);
        expect("f:5", 1, 5);
        expect("5:l", 5, 8);
        expect("f:50p", 1, 4);
        expect("10p:30p", 1, 3);
        expect("F:L", 1, 8);

        // Percentages resolve from the actual line count and round up.
        assert_eq!(
            betw_range("f:10p", 10).unwrap(),
            FileLineRange::Between(1, 1)
        );
        assert_eq!(
            betw_range("10p:30p", 10).unwrap(),
            FileLineRange::Between(1, 3)
        );
        assert_eq!(
            betw_range("f:10p", 11).unwrap(),
            FileLineRange::Between(1, 2)
        );
        assert_eq!(betw_range("m", 1).unwrap(), FileLineRange::Between(1, 1));
        assert_eq!(betw_range("m", 2).unwrap(), FileLineRange::Between(1, 1));

        assert!(parse_betw_spec("0p").is_none());
        assert!(parse_betw_spec("101p").is_none());
        assert!(parse_betw_spec("0").is_none());
        assert!(parse_betw_spec("1:2:3").is_none());
    }

    #[test]
    fn flags_and_extras_are_rejected() {
        assert!(matches!(
            parse(Kind::Head, "-5"),
            Err(ParseError::BadArg(_))
        ));
        assert!(matches!(
            parse(Kind::Head, "5 a.txt b.txt"),
            Err(ParseError::BadArg(_))
        ));
        assert!(matches!(
            parse(Kind::Betw, "3:7 a.txt b.txt"),
            Err(ParseError::BadArg(_))
        ));
        assert!(matches!(
            parse(Kind::Betw, "-3:7"),
            Err(ParseError::BadArg(_))
        ));
    }
}
