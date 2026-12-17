//! Shell line expansions that run before alias expansion: `!!` / `!?`
//! history references, `{…}` brace expansion, `$(…)` command substitution and
//! the readline `Alt+.` helper.

use std::path::Path;
use std::process::{Command, Stdio};

/// Replace every `!!` in `line` with the previous command. A line without a
/// previous command is returned unchanged ("event not found" is left to the
/// command executor instead of silently dropping the input).
pub(crate) fn expand_history_refs(line: &str, previous: Option<&str>) -> String {
    let Some(previous) = previous else {
        return line.to_string();
    };
    if !line.contains("!!") {
        return line.to_string();
    }
    let mut out = String::with_capacity(line.len() + previous.len());
    let mut rest = line;
    while let Some(pos) = rest.find("!!") {
        out.push_str(&rest[..pos]);
        out.push_str(previous);
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

/// Last whitespace-separated word of a command line (`Alt+.` inserts it).
pub(crate) fn last_argument(line: &str) -> Option<String> {
    line.split_whitespace().last().map(|s| s.to_string())
}

/// Replace every `!?` in `line` with the previous command's last argument —
/// the same word `Alt+.` inserts, but usable inline and mid-line
/// (`cd !?`, `cat !? | head`). Like `!!`, a line with no previous command is
/// returned unchanged so the input is not silently mangled.
pub(crate) fn expand_last_argument_refs(line: &str, previous: Option<&str>) -> String {
    let Some(last) = previous.and_then(last_argument) else {
        return line.to_string();
    };
    if !line.contains("!?") {
        return line.to_string();
    }
    let mut out = String::with_capacity(line.len() + last.len());
    let mut rest = line;
    while let Some(pos) = rest.find("!?") {
        out.push_str(&rest[..pos]);
        out.push_str(&last);
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

/// Destructive commands whose brace-expanded form deserves a preview before
/// it runs. Privilege wrappers are looked through (`sudo rmf …`).
pub(crate) fn is_risky_command(line: &str) -> bool {
    let mut words = line.split_whitespace();
    let mut head = words.next().unwrap_or("").to_ascii_lowercase();
    if matches!(head.as_str(), "sudo" | "doas" | "gsudo" | "runas") {
        head = words.next().unwrap_or("").to_ascii_lowercase();
    }
    matches!(
        head.as_str(),
        "rmf"
            | "rmd"
            | "rnmf"
            | "rnmd"
            | "mv"
            | "cp"
            | "deadlock"
            | "rm"
            | "rmdir"
            | "rd"
            | "del"
            | "erase"
            | "shred"
    )
}

/// How many `$(…)` references one line may expand. A pathological line must
/// not turn into a hundred child processes.
const MAX_SUBSTITUTIONS: usize = 32;

/// Expand `$(…)` command substitutions in a whole command line.
///
/// The inner text is run as its own ntc command line — built-ins, run
/// aliases, `@teleport` jumps and system programs all work, and a pipeline
/// inside the parentheses is fine — and its standard output replaces the
/// reference with the trailing newlines dropped, the way `$(cmd)` behaves in
/// bash. That makes `cd $(where)` land in the ntc binary's directory and
/// `say nice: $(spec | enhash sha256)` print `nice: <hash>`.
///
/// Rules:
/// - several references on one line expand left to right;
/// - nested references are expanded by the child process, one level each;
/// - `'$(…)'` in single quotes is literal (bash's rule), `"$(…)"` expands;
/// - a reference whose command fails keeps its literal text, so a typo — or a
///   ranfile `$(VAR)` typed on the command line — cannot silently disappear;
/// - an unclosed `$(` leaves the rest of the line alone.
pub(crate) fn expand_command_substitution(line: &str, cwd: &Path) -> String {
    if !line.contains("$(") {
        return line.to_string();
    }
    expand_substitutions(line, |inner| run_substitution(inner, cwd))
}

/// The scanner behind [`expand_command_substitution`], with the runner passed
/// in so the splicing rules can be tested without spawning ntc.
fn expand_substitutions<F>(line: &str, run: F) -> String
where
    F: Fn(&str) -> Option<String>,
{
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    let mut done = 0usize;
    while done < MAX_SUBSTITUTIONS {
        let Some(start) = find_substitution(rest) else {
            break;
        };
        out.push_str(&rest[..start]);
        let inner_start = start + 2;
        let Some(close) = matching_paren(&rest[inner_start..]) else {
            // Unclosed `$(`: keep everything from here verbatim.
            out.push_str(&rest[start..]);
            return out;
        };
        let inner = &rest[inner_start..inner_start + close];
        match run(inner) {
            Some(value) => out.push_str(&value),
            None => {
                out.push_str("$(");
                out.push_str(inner);
                out.push(')');
            }
        }
        rest = &rest[inner_start + close + 1..];
        done += 1;
    }
    out.push_str(rest);
    out
}

/// Byte offset of the first `$(` outside single quotes, if any.
fn find_substitution(line: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    let mut single = false;
    let mut double = false;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\'' if !double => single = !single,
            b'"' if !single => double = !double,
            b'$' if !single && bytes.get(i + 1) == Some(&b'(') => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// Offset of the `)` that closes a `$(` group, given the text just after the
/// `(`. Parentheses nested inside are counted; quoted text is skipped.
fn matching_paren(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut single = false;
    let mut double = false;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\'' if !double => single = !single,
            b'"' if !single => double = !double,
            b'(' if !single => depth += 1,
            b')' if !single => {
                if depth == 0 {
                    return Some(i);
                }
                depth -= 1;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Run one substitution and return the text that replaces it.
///
/// `None` means "leave the reference literal": the command failed, or ntc
/// itself could not be started. A successful command's stderr is forwarded,
/// so warnings stay visible without landing inside the command line.
fn run_substitution(inner: &str, cwd: &Path) -> Option<String> {
    let inner = inner.trim();
    if inner.is_empty() {
        return Some(String::new());
    }
    let exe = std::env::current_exe().ok()?;
    let child = Command::new(exe)
        .arg("-c")
        .arg(inner)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let output = child.wait_with_output().ok()?;
    if !output.status.success() {
        return None;
    }
    if !output.stderr.is_empty() {
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Some(text.trim_end_matches(['\n', '\r']).to_string())
}

/// Expand `{…}` groups in a whole command line.
///
/// Supported forms:
///   - `{1..5}` / `{1..9..2}` — numeric ranges (step is the third part)
///   - `{a..z}` / `{A-Z}`    — single-character ranges
///   - `{png,jpg,ico}`       — comma-separated alternatives
///
/// Each alternative becomes its own command, joined with ` ; `. This is what
/// ntc's file commands expect (`mkd pdir/{a,b}` → `mkd pdir/a ; mkd pdir/b`),
/// because they split operands on commas rather than whitespace. Pipes and
/// redirects are duplicated with each command, so `echo {a,b} | head` pipes
/// both lines independently.
pub(crate) fn expand_braces(line: &str) -> String {
    let words = split_words(line);
    let mut combos: Vec<Vec<String>> = vec![Vec::new()];
    let mut changed = false;
    for word in &words {
        let alternatives = expand_word(word);
        if alternatives.len() > 1 {
            changed = true;
        }
        let mut next: Vec<Vec<String>> = Vec::new();
        for combo in &combos {
            for alternative in &alternatives {
                let mut row = combo.clone();
                row.push(alternative.clone());
                next.push(row);
            }
        }
        combos = next;
        // A pathological line must not explode into thousands of commands.
        if combos.len() > 1024 {
            return line.to_string();
        }
    }
    if !changed {
        return line.to_string();
    }
    combos
        .into_iter()
        .map(|combo| combo.join(" "))
        .collect::<Vec<_>>()
        .join(" ; ")
}

/// Split on whitespace outside single/double quotes; quotes stay in the
/// token and spaces inside quotes do not split it.
fn split_words(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for ch in input.chars() {
        if let Some(q) = quote {
            current.push(ch);
            if ch == q {
                quote = None;
            }
            continue;
        }
        if ch == '\'' || ch == '"' {
            quote = Some(ch);
            current.push(ch);
            continue;
        }
        if ch.is_whitespace() {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
            continue;
        }
        current.push(ch);
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

/// Expand every brace group in one word, returning all alternatives.
/// Groups inside quotes are left alone. Unsupported groups (`{name}`) stay
/// literal.
fn expand_word(word: &str) -> Vec<String> {
    let chars: Vec<char> = word.chars().collect();
    let mut quote: Option<char> = None;
    let mut open = None;
    for (i, ch) in chars.iter().enumerate() {
        if let Some(q) = quote {
            if *ch == q {
                quote = None;
            }
            continue;
        }
        match *ch {
            '\'' | '"' => quote = Some(*ch),
            '{' => {
                open = Some(i);
                break;
            }
            _ => {}
        }
    }
    let Some(open) = open else {
        return vec![word.to_string()];
    };
    let mut close = None;
    for (i, ch) in chars.iter().enumerate().skip(open + 1) {
        if *ch == '}' {
            close = Some(i);
            break;
        }
    }
    let Some(close) = close else {
        return vec![word.to_string()];
    };
    let body: String = chars[open + 1..close].iter().collect();
    let Some(options) = expand_body(&body) else {
        return vec![word.to_string()];
    };
    let prefix: String = chars[..open].iter().collect();
    let suffix: String = chars[close + 1..].iter().collect();
    let mut out = Vec::new();
    for option in options {
        for tail in expand_word(&suffix) {
            out.push(format!("{}{}{}", prefix, option, tail));
        }
    }
    out
}

/// Alternatives for one brace body, or `None` when it is not expandable.
fn expand_body(body: &str) -> Option<Vec<String>> {
    if body.contains(',') {
        return Some(body.split(',').map(|s| s.to_string()).collect());
    }
    if body.contains("..") {
        return expand_range(body);
    }
    // `{A-Z}` / `{a-z}` shorthand for a one-character range.
    let chars: Vec<char> = body.chars().collect();
    if chars.len() == 3 && chars[1] == '-' {
        return char_range(chars[0], chars[2], 1);
    }
    None
}

/// `start..end[..step]` for numbers or single characters.
fn expand_range(body: &str) -> Option<Vec<String>> {
    let parts: Vec<&str> = body.split("..").collect();
    if parts.len() < 2 || parts.len() > 3 {
        return None;
    }
    let start = parts[0].trim();
    let end = parts[1].trim();
    let step = parts.get(2).and_then(|s| s.trim().parse::<i64>().ok());

    if let (Ok(a), Ok(b)) = (start.parse::<i64>(), end.parse::<i64>()) {
        let step = step.unwrap_or(if a <= b { 1 } else { -1 });
        if step == 0 {
            return None;
        }
        let step = if a <= b { step.abs() } else { -step.abs() };
        let mut out = Vec::new();
        let mut i = a;
        while (step > 0 && i <= b) || (step < 0 && i >= b) {
            out.push(i.to_string());
            i = i.saturating_add(step);
            if out.len() >= 10_000 {
                break;
            }
        }
        return Some(out);
    }

    let mut sc = start.chars();
    let a = sc.next()?;
    if sc.next().is_some() {
        return None;
    }
    let mut ec = end.chars();
    let b = ec.next()?;
    if ec.next().is_some() {
        return None;
    }
    let step = step.unwrap_or(if a <= b { 1 } else { -1 });
    if step == 0 {
        return None;
    }
    let step = if a <= b { step.abs() } else { -step.abs() } as i32;
    char_range(a, b, step)
}

fn char_range(a: char, b: char, step: i32) -> Option<Vec<String>> {
    let away = if a <= b { step.abs() } else { -step.abs() };
    if away == 0 {
        return None;
    }
    let mut out = Vec::new();
    let mut code = a as i32;
    let end = b as i32;
    while (away > 0 && code <= end) || (away < 0 && code >= end) {
        if let Some(ch) = char::from_u32(code as u32) {
            out.push(ch.to_string());
        }
        code += away;
        if out.len() >= 10_000 {
            break;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_reference_repeats_the_previous_command() {
        assert_eq!(
            expand_history_refs("sudo !!", Some("ls -l /tmp")),
            "sudo ls -l /tmp"
        );
        assert_eq!(expand_history_refs("!!", Some("pwd")), "pwd");
        assert_eq!(expand_history_refs("echo hi", Some("pwd")), "echo hi");
        assert_eq!(expand_history_refs("!!", None), "!!");
    }

    #[test]
    fn last_argument_is_the_final_word() {
        assert_eq!(last_argument("ls -l /tmp").as_deref(), Some("/tmp"));
        assert_eq!(last_argument("  "), None);
    }

    #[test]
    fn last_argument_reference_inserts_the_previous_last_word() {
        assert_eq!(
            expand_last_argument_refs("cd !?", Some("ls -l /tmp")),
            "cd /tmp"
        );
        assert_eq!(
            expand_last_argument_refs("cat !? !?", Some("gs a.txt")),
            "cat a.txt a.txt"
        );
        assert_eq!(expand_last_argument_refs("!?", Some("pwd")), "pwd");
        assert_eq!(expand_last_argument_refs("echo hi", Some("pwd")), "echo hi");
        assert_eq!(expand_last_argument_refs("cd !?", None), "cd !?");
        assert_eq!(expand_last_argument_refs("cd !?", Some("   ")), "cd !?");
    }

    #[test]
    fn risky_commands_are_recognised_through_privilege_wrappers() {
        assert!(is_risky_command("rmf *.{png,jpg}"));
        assert!(is_risky_command("sudo rm -rf /tmp/x"));
        assert!(is_risky_command("rnmf old{1..3}"));
        assert!(!is_risky_command("echo {1..3}"));
        assert!(!is_risky_command("mkd dir{1..3}"));
    }

    #[test]
    fn numeric_and_character_ranges() {
        assert_eq!(
            expand_braces("echo {1..4}"),
            "echo 1 ; echo 2 ; echo 3 ; echo 4"
        );
        assert_eq!(expand_braces("echo {1..7..3}"), "echo 1 ; echo 4 ; echo 7");
        assert_eq!(expand_braces("echo {5..1..2}"), "echo 5 ; echo 3 ; echo 1");
        assert_eq!(
            expand_braces("echo {a..d}"),
            "echo a ; echo b ; echo c ; echo d"
        );
        assert_eq!(
            expand_braces("echo {A-Z}"),
            "echo A ; echo B ; echo C ; echo D ; echo E ; echo F ; echo G ; echo H ; echo I ; echo J ; echo K ; echo L ; echo M ; echo N ; echo O ; echo P ; echo Q ; echo R ; echo S ; echo T ; echo U ; echo V ; echo W ; echo X ; echo Y ; echo Z"
        );
    }

    #[test]
    fn comma_lists_and_prefixes_become_separate_commands() {
        assert_eq!(
            expand_braces("rmf *.{png,jpg,ico}"),
            "rmf *.png ; rmf *.jpg ; rmf *.ico"
        );
        assert_eq!(
            expand_braces("mkd pdir/{sdir1,sdir2,sdir3}"),
            "mkd pdir/sdir1 ; mkd pdir/sdir2 ; mkd pdir/sdir3"
        );
        assert_eq!(
            expand_braces("mkd pdir/shiyan{1..3}"),
            "mkd pdir/shiyan1 ; mkd pdir/shiyan2 ; mkd pdir/shiyan3"
        );
        assert_eq!(
            expand_braces("echo {a,b} | head"),
            "echo a | head ; echo b | head"
        );
    }

    #[test]
    fn literal_and_quoted_braces_stay_put() {
        assert_eq!(expand_braces("echo {name}"), "echo {name}");
        assert_eq!(expand_braces("echo '{1..3}'"), "echo '{1..3}'");
        assert_eq!(expand_braces("echo {a,b"), "echo {a,b");
    }

    /// A stand-in runner: the map decides what each reference "prints", and a
    /// missing entry means the command failed.
    fn fake_runner(
        outputs: &'static [(&'static str, &'static str)],
    ) -> impl Fn(&str) -> Option<String> {
        move |inner: &str| {
            outputs
                .iter()
                .find(|(cmd, _)| *cmd == inner)
                .map(|(_, out)| out.to_string())
        }
    }

    #[test]
    fn a_substitution_is_replaced_by_its_output() {
        let run = fake_runner(&[("where", r"C:\tools\ntc.exe")]);
        assert_eq!(
            expand_substitutions("cd $(where)", &run),
            r"cd C:\tools\ntc.exe"
        );
        // The reference can be part of a word, and several expand in order.
        assert_eq!(
            expand_substitutions("say ver=$(where) done", &run),
            r"say ver=C:\tools\ntc.exe done"
        );
        assert_eq!(
            expand_substitutions("cp $(where) $(where)", &run),
            r"cp C:\tools\ntc.exe C:\tools\ntc.exe"
        );
    }

    #[test]
    fn nested_references_hand_the_whole_inner_line_to_the_runner() {
        // Nesting is resolved by the child process, so the scanner must not
        // stop at the first `)`.
        let run = fake_runner(&[("enhash sha256 $(spec)", "abc123")]);
        assert_eq!(
            expand_substitutions("say nice: $(enhash sha256 $(spec))", &run),
            "say nice: abc123"
        );
        // Parentheses that are not a reference stay put.
        assert_eq!(
            expand_substitutions("say $(echo hi)", &fake_runner(&[("echo hi", "hi")])),
            "say hi"
        );
    }

    #[test]
    fn quotes_and_unclosed_groups_keep_their_text() {
        let run = fake_runner(&[("where", "/bin/ntc")]);
        // Single quotes are literal (bash's rule); double quotes expand.
        assert_eq!(
            expand_substitutions("ran add b -c 'echo $(where)'", &run),
            "ran add b -c 'echo $(where)'"
        );
        assert_eq!(
            expand_substitutions("say \"$(where)\"", &run),
            "say \"/bin/ntc\""
        );
        // A `$(` without its `)` leaves the rest of the line alone.
        assert_eq!(
            expand_substitutions("say $(where", &run),
            "say $(where"
        );
        assert_eq!(expand_substitutions("say $ (where)", &run), "say $ (where)");
    }

    #[test]
    fn a_failing_command_keeps_the_reference_literal() {
        // No entry → the runner returns None, the way a failed command does.
        let run = fake_runner(&[]);
        assert_eq!(
            expand_substitutions("ran add b -c \"echo $(CC)\"", &run),
            "ran add b -c \"echo $(CC)\""
        );
    }
}
