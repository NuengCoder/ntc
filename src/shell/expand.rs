//! Shell line expansions that run before alias expansion: `!!` / `!?`
//! history references, `{…}` brace expansion, and the readline `Alt+.`
//! helper.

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
}
