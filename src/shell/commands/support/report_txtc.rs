//! Shared `txtc` parsing and line-number selection.

use crate::config::Config;

use super::report_view::{next_count, tokenize_spans};

/// Parsed `txtc` args: an optional file plus display range flags and the
/// `--line` / `--no-line` override. Flags may come before or after the file
/// (`txtc --line a.txt`).
#[derive(Debug, Default)]
pub(crate) struct TxtcArgs {
    pub file: Option<String>,
    pub head: Option<usize>,
    pub tail: Option<usize>,
    pub betw: Option<String>,
    pub lines: Option<bool>,
}

/// Parse `txtc` args. `Err((key, arg))` is a lang key plus the offending
/// value for `print_error(&t!(key, arg))`, mirroring [`parse_txtf_args`].
pub(crate) fn parse_txtc_args(args: &str) -> Result<TxtcArgs, (String, String)> {
    let mut out = TxtcArgs::default();
    let toks: Vec<String> = tokenize_spans(args)
        .into_iter()
        .map(|(s, _, _)| s)
        .collect();
    let mut i = 0;
    while i < toks.len() {
        match toks[i].as_str() {
            "--head" => match next_count(&toks, i) {
                Some(n) => {
                    out.head = Some(n);
                    i += 1;
                }
                None => {
                    return Err((
                        "cmd.report.invalid_count".to_string(),
                        toks.get(i + 1).cloned().unwrap_or_default(),
                    ));
                }
            },
            "--tail" => match next_count(&toks, i) {
                Some(n) => {
                    out.tail = Some(n);
                    i += 1;
                }
                None => {
                    return Err((
                        "cmd.report.invalid_count".to_string(),
                        toks.get(i + 1).cloned().unwrap_or_default(),
                    ));
                }
            },
            "--betw" => match toks.get(i + 1) {
                Some(v) => {
                    out.betw = Some(v.clone());
                    i += 1;
                }
                None => {
                    return Err(("cmd.report.invalid_range".to_string(), String::new()));
                }
            },
            "--line" | "--lines" | "-l" => out.lines = Some(true),
            "--no-line" | "--no-lines" | "-nl" => out.lines = Some(false),
            other => {
                if out.file.is_some() {
                    return Err(("cmd.report.unknown_option".to_string(), other.to_string()));
                }
                out.file = Some(other.to_string());
            }
        }
        i += 1;
    }
    Ok(out)
}

/// Effective line-number setting for one `txtc` call: an explicit
/// `--line`/`--no-line` always wins over the config default, exactly like
/// `txtf`. Shared with the interactive picker so both paths agree.
pub(crate) fn txtc_show_lines(lines: Option<bool>) -> bool {
    lines.unwrap_or_else(Config::global_get_show_line_numbers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_txtc_args_file_and_line_flags() {
        let a = parse_txtc_args("a.txt").unwrap();
        assert_eq!(a.file.as_deref(), Some("a.txt"));
        assert_eq!(a.lines, None);

        let a = parse_txtc_args("--line a.txt").unwrap();
        assert_eq!((a.file.as_deref(), a.lines), (Some("a.txt"), Some(true)));

        let a = parse_txtc_args("a.txt --no-line").unwrap();
        assert_eq!((a.file.as_deref(), a.lines), (Some("a.txt"), Some(false)));

        // Short forms.
        assert_eq!(parse_txtc_args("-l a.txt").unwrap().lines, Some(true));
        assert_eq!(parse_txtc_args("a.txt -nl").unwrap().lines, Some(false));

        // Flags only, no file: the picker runs with the override.
        let a = parse_txtc_args("--no-line").unwrap();
        assert_eq!(a.file, None);
        assert_eq!(a.lines, Some(false));

        // Quoted names with spaces survive.
        let a = parse_txtc_args("--line \"my file.txt\"").unwrap();
        assert_eq!(a.file.as_deref(), Some("my file.txt"));

        // A second bare token is an error, never silent.
        assert!(parse_txtc_args("a.txt b.txt").is_err());
        // Range flags mirror txtf.
        let a = parse_txtc_args("a.txt --head 5").unwrap();
        assert_eq!((a.file.as_deref(), a.head), (Some("a.txt"), Some(5)));
        let a = parse_txtc_args("--tail 3 --betw f:50p a.txt").unwrap();
        assert_eq!(a.tail, Some(3));
        assert_eq!(a.betw.as_deref(), Some("f:50p"));
        assert!(parse_txtc_args("--head 0 a.txt").is_err());
        assert!(parse_txtc_args("--betw").is_err());

        // An explicit flag always wins over the configured default, so
        // `txtc --no-line` can never keep line numbers — same rule as txtf.
        assert!(!txtc_show_lines(Some(false)));
        assert!(txtc_show_lines(Some(true)));
    }
}
