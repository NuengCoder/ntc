//! Glob pattern matching for persistent ignore/care values.
//!
//! Ignore and care values are stored verbatim, so a pattern like `.release*`
//! keeps matching directories (and files/extensions) created later. Matching
//! is case-insensitive and anchored to the whole name; `*` matches any run of
//! characters (including none) and `?` matches exactly one character.

/// True when `pattern` contains a supported wildcard.
pub(crate) fn has_wildcard(pattern: &str) -> bool {
    pattern.contains('*') || pattern.contains('?')
}

/// Case-insensitive, anchored `*` / `?` glob match.
pub(crate) fn glob_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().flat_map(char::to_lowercase).collect();
    let text: Vec<char> = text.chars().flat_map(char::to_lowercase).collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star, mut mark) = (None::<usize>, 0usize);

    while ti < text.len() {
        if pi < pattern.len() && (pattern[pi] == '?' || pattern[pi] == text[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < pattern.len() && pattern[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(start) = star {
            pi = start + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }

    while pi < pattern.len() && pattern[pi] == '*' {
        pi += 1;
    }
    pi == pattern.len()
}

/// True when `name` matches any stored value exactly (case-insensitive) or
/// through a `*` / `?` glob.
pub(crate) fn matches_any<'a, I>(patterns: I, name: &str) -> bool
where
    I: IntoIterator<Item = &'a String>,
{
    for pattern in patterns {
        if pattern == name || pattern.eq_ignore_ascii_case(name) {
            return true;
        }
        if has_wildcard(pattern) && glob_match(pattern, name) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn set(values: &[&str]) -> HashSet<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn star_matches_release_siblings() {
        let values = set(&[".release*"]);
        assert!(matches_any(&values, ".release-1"));
        assert!(matches_any(&values, ".release2"));
        assert!(matches_any(&values, ".release4"));
        assert!(!matches_any(&values, "release-1"));
        assert!(!matches_any(&values, "src"));
    }

    #[test]
    fn question_matches_exactly_one_character() {
        assert!(glob_match("build?", "build1"));
        assert!(glob_match("build?", "BUILD2"));
        assert!(!glob_match("build?", "build"));
        assert!(!glob_match("build?", "build12"));
    }

    #[test]
    fn exact_values_match_case_insensitively() {
        let values = set(&["node_modules"]);
        assert!(matches_any(&values, "node_modules"));
        assert!(matches_any(&values, "NODE_MODULES"));
    }

    #[test]
    fn globs_are_case_insensitive_and_anchored() {
        assert!(glob_match("*.LOG", "server.log"));
        assert!(!glob_match("*.LOG", "server.log.bak"));
        assert!(!glob_match("log", "server.log"));
    }
}
