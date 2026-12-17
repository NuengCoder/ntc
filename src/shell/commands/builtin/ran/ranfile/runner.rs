use crate::config::Config;
use crate::output::{print_error, print_info, print_success, print_warning};
use crate::shell::commands::builtin::ran::ranfile::parser::{expand_command, parse, resolve};
use crate::shell::commands::builtin::ran::ranfile::platform;
use crate::shell::commands::builtin::ran::ranfile::types::Ranfile;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Run a specific target by name (e.g. "build"), or `"standalone"` if none given.
///
/// With `dry_run` the resolved plan is printed and nothing is executed.
pub(crate) fn run_target(
    name: &str,
    cwd: &Path,
    dry_run: bool,
    exec_fn: &mut dyn FnMut(&str, &Path) -> Result<bool>,
) -> Result<bool> {
    let ranfile = parse(cwd)?;

    // Verify target exists
    if !ranfile.targets.contains_key(name) {
        print_error(&format!("Target '{}' not found in NTCRANFILE.toml", name));
        println!("{}", t!("ranfile.runner.hint", "ran list".green()));
        return Ok(false);
    }

    // A target that belongs to another platform is refused, not attempted: its
    // command is written for that OS and would fail somewhere confusing.
    if let Some(message) = os_refusal(name, &ranfile.targets[name].os) {
        print_error(&message);
        return Ok(false);
    }

    // Resolve topological order
    let order = match resolve_order(name, &ranfile) {
        Ok(o) => o,
        Err(e) => {
            print_error(&e);
            return Ok(false);
        }
    };

    // A dependency for another platform is skipped, not failed; say so rather
    // than leaving the user to wonder where a step went.
    let skipped = skipped_deps(name, &ranfile);
    if !skipped.is_empty() {
        let list = skipped
            .iter()
            .map(|(dep, os)| format!("{} [{}]", dep, os))
            .collect::<Vec<_>>()
            .join(", ");
        print_info(&t!("ran.skip_os", list));
    }

    if dry_run {
        print_plan(name, cwd, &ranfile, &order);
        return Ok(true);
    }

    // `[env]` is scoped to the run: every target (and anything it calls)
    // sees these variables, and the caller's environment is restored after.
    let _env_scope = EnvScope::apply(&ranfile.env);

    // Execute each target in order
    let show_info = Config::global_get_exec_info_enabled();
    let mut failed = false;
    let mut failure_error: Option<anyhow::Error> = None;
    for target_name in &order {
        let target = &ranfile.targets[target_name];
        let cmd = expand_command(&target.cmd, &ranfile);

        if !cmd.is_empty() {
            if show_info {
                println!();
                print_info(&format!("[{}] Executing: {}", target_name, cmd));
                println!();
            }

            match exec_fn(&cmd, cwd) {
                Ok(true) => {}
                Ok(false) => {
                    print_error(&format!("[{}] Command failed — aborting", target_name));
                    failed = true;
                    break;
                }
                Err(error) => {
                    print_error(&format!("[{}] Command failed — aborting", target_name));
                    failed = true;
                    failure_error = Some(error);
                    break;
                }
            }
        } else if target.deps.is_empty()
            && target.good.trim().is_empty()
            && target.bad.trim().is_empty()
        {
            // Target with no cmd and no deps — nothing to do
            print_warning(&format!("[{}] No command or dependencies", target_name));
        } else if show_info {
            print_info(&format!("[{}] Dependencies satisfied", target_name));
        }
    }

    // Hooks belong to the target the user asked for: a dependency's hooks are
    // never carried into this run. `good` runs after a clean plan, `bad` after
    // any failure or abort.
    let root = &ranfile.targets[name];
    let (hook, label) = if failed {
        (&root.bad, t!("ran.hook_bad"))
    } else {
        (&root.good, t!("ran.hook_good"))
    };
    if !hook.trim().is_empty() {
        let cmd = expand_command(hook, &ranfile);
        if show_info {
            println!();
            print_info(&format!("[{}] {}: {}", name, label, cmd));
            println!();
        }
        let message = if failed {
            t!("ran.bad_failed", name)
        } else {
            t!("ran.good_failed", name)
        };
        match exec_fn(&cmd, cwd) {
            Ok(true) => {}
            Ok(false) => {
                print_error(&message);
                // Keep the original failure if there was one; otherwise the
                // hook failure is what makes this run fail.
                if failure_error.is_none() {
                    return Ok(false);
                }
            }
            Err(error) => {
                print_error(&message);
                if failure_error.is_none() {
                    failure_error = Some(error);
                }
            }
        }
    }

    if let Some(error) = failure_error {
        return Err(error);
    }
    if failed {
        return Ok(false);
    }

    if show_info {
        print_success(&format!("Target '{}' completed successfully.", name));
    }
    Ok(true)
}

/// Show one target's file, dependencies, expanded command and execution
/// order without running anything.
pub(crate) fn print_target_info(name: &str, cwd: &Path) -> Result<bool> {
    let ranfile = parse(cwd)?;
    if !ranfile.targets.contains_key(name) {
        print_error(&format!("Target '{}' not found in NTCRANFILE.toml", name));
        println!("{}", t!("ranfile.runner.hint", "ran list".green()));
        return Ok(false);
    }

    let order = match resolve_order(name, &ranfile) {
        Ok(order) => order,
        Err(error) => {
            print_error(&error);
            return Ok(false);
        }
    };
    let target = &ranfile.targets[name];
    let cmd = expand_command(&target.cmd, &ranfile);
    let file = resolve(cwd)
        .map(|(path, _)| {
            path.file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| path.display().to_string())
        })
        .unwrap_or_else(|| "NTCRANFILE".to_string());
    let none = t!("ran.info_none");
    let deps = if target.deps.is_empty() {
        none.clone()
    } else {
        target.deps.join(", ")
    };

    println!("{}", t!("ran.info_title", name).cyan().bold());
    println!("{}", t!("ran.info_file", file).dimmed());
    if !target.comment.trim().is_empty() {
        println!("{}", t!("ran.info_comment", target.comment.trim()).dimmed());
    }
    println!("{}", t!("ran.info_deps", deps).dimmed());
    if let Some(os) = os_line(&target.os) {
        println!("{}", os.dimmed());
    }
    println!("{}", t!("ran.info_order", order.join(" -> ")).dimmed());
    println!("{}", t!("ran.info_command").dimmed());
    if cmd.is_empty() {
        println!("    {}", none.dimmed());
    } else {
        println!("    {}", cmd.dimmed());
    }
    let good = expanded_or_none(&target.good, &ranfile, &none);
    let bad = expanded_or_none(&target.bad, &ranfile, &none);
    println!("{}", t!("ran.info_good", good).dimmed());
    println!("{}", t!("ran.info_bad", bad).dimmed());

    if !ranfile.env.is_empty() {
        let mut env: Vec<String> = ranfile
            .env
            .iter()
            .map(|(key, value)| format!("{}={}", key, value))
            .collect();
        env.sort();
        println!("{}", t!("ran.info_env", env.join(" ")).dimmed());
    }

    Ok(true)
}

/// Why a target may not run here, when its `os` list excludes this platform.
///
/// A misspelled platform is refused on every OS: silently matching nothing
/// would turn `os = ["winows"]` into a target that never runs anywhere.
fn os_refusal(name: &str, os: &[String]) -> Option<String> {
    if os.is_empty() {
        return None;
    }
    let unknown = platform::unknown(os);
    if !unknown.is_empty() {
        return Some(t!(
            "ran.refuse_os_unknown",
            name,
            unknown.join(", "),
            platform::accepted()
        ));
    }
    if platform::applies(os) {
        return None;
    }
    Some(t!(
        "ran.refuse_os",
        name,
        platform::label(os),
        platform::host_label()
    ))
}

/// `os:` line for `ran info`, or `None` when the target runs everywhere.
fn os_line(os: &[String]) -> Option<String> {
    if os.is_empty() {
        return None;
    }
    Some(if platform::applies(os) {
        t!("ran.info_os", platform::label(os))
    } else {
        t!(
            "ran.info_os_other",
            platform::label(os),
            platform::host_label()
        )
    })
}

/// Dependencies of `name` that belong to another platform, with their label.
///
/// Collected before a run so a skipped step is announced once instead of
/// disappearing from the plan without explanation.
pub(crate) fn skipped_deps(name: &str, ranfile: &Ranfile) -> Vec<(String, String)> {
    fn walk(
        current: &str,
        ranfile: &Ranfile,
        seen: &mut HashSet<String>,
        out: &mut Vec<(String, String)>,
    ) {
        let Some(target) = ranfile.targets.get(current) else {
            return;
        };
        for dep in &target.deps {
            if !seen.insert(dep.clone()) {
                continue;
            }
            let Some(dependency) = ranfile.targets.get(dep) else {
                continue;
            };
            if platform::applies(&dependency.os) {
                walk(dep, ranfile, seen, out);
            } else {
                out.push((dep.clone(), platform::label(&dependency.os)));
            }
        }
    }

    let mut seen = HashSet::new();
    let mut out = Vec::new();
    walk(name, ranfile, &mut seen, &mut out);
    out.sort();
    out
}

/// Expanded command, or the localized "(none)" placeholder.
fn expanded_or_none(cmd: &str, ranfile: &Ranfile, none: &str) -> String {
    if cmd.trim().is_empty() {
        none.to_string()
    } else {
        expand_command(cmd, ranfile)
    }
}

/// Print what `run_target` would do, in execution order.
fn print_plan(name: &str, cwd: &Path, ranfile: &Ranfile, order: &[String]) {
    println!();
    println!("{}", t!("ran.dry_run.title").yellow().bold());
    println!("{}", t!("ran.dry_run.header", name, cwd.display()).dimmed());
    println!();

    for (idx, target_name) in order.iter().enumerate() {
        let target = &ranfile.targets[target_name];
        println!(
            "[{}/{}] {}",
            (idx + 1).to_string().cyan(),
            order.len().to_string().cyan(),
            target_name.green().bold()
        );
        let cmd = expand_command(&target.cmd, &ranfile);
        if !cmd.is_empty() {
            println!("    {}", cmd.dimmed());
        }
    }

    // Only the requested target carries its hooks; dependencies never do.
    let root = &ranfile.targets[name];
    if !root.good.trim().is_empty() {
        println!();
        println!(
            "{}",
            t!("ran.dry_run.good", expand_command(&root.good, ranfile)).dimmed()
        );
    }
    if !root.bad.trim().is_empty() {
        println!(
            "{}",
            t!("ran.dry_run.bad", expand_command(&root.bad, ranfile)).dimmed()
        );
    }

    println!();
    if !ranfile.env.is_empty() {
        let mut env: Vec<String> = ranfile
            .env
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect();
        env.sort();
        println!("{}", t!("ran.dry_run.env", env.join(" ")).dimmed());
    }
    println!(
        "{}",
        t!("ran.dry_run.summary", order.len(), order.join(" -> "))
    );
    println!();
}

/// Temporarily sets `[env]` entries for the duration of a run.
///
/// Commands are executed in this process (system commands inherit its
/// environment), so the variables are set here and the previous values are
/// restored when the guard drops — including after an error or a panic.
struct EnvScope {
    previous: Vec<(String, Option<std::ffi::OsString>)>,
}

impl EnvScope {
    fn apply(env: &HashMap<String, String>) -> Self {
        let mut previous = Vec::with_capacity(env.len());
        for (key, value) in env {
            previous.push((key.clone(), std::env::var_os(key)));
            std::env::set_var(key, value);
        }
        Self { previous }
    }
}

impl Drop for EnvScope {
    fn drop(&mut self) {
        for (key, value) in self.previous.drain(..) {
            match value {
                Some(previous) => std::env::set_var(key, previous),
                None => std::env::remove_var(key),
            }
        }
    }
}

/// Topologically sort the dependency graph for the given target.
pub(crate) fn resolve_order(name: &str, ranfile: &Ranfile) -> Result<Vec<String>, String> {
    let mut visited: HashSet<String> = HashSet::new();
    let mut order: Vec<String> = Vec::new();

    fn dfs(
        current: &str,
        ranfile: &Ranfile,
        visited: &mut HashSet<String>,
        stack: &mut HashSet<String>,
        order: &mut Vec<String>,
    ) -> Result<(), String> {
        if stack.contains(current) {
            return Err(format!(
                "Circular dependency detected involving target '{}'",
                current
            ));
        }
        if visited.contains(current) {
            return Ok(());
        }
        visited.insert(current.to_string());
        stack.insert(current.to_string());

        if let Some(target) = ranfile.targets.get(current) {
            for dep in &target.deps {
                if !ranfile.targets.contains_key(dep) {
                    return Err(format!(
                        "Target '{}' depends on '{}' but '{}' is not defined",
                        current, dep, dep
                    ));
                }
                // A dependency for another platform is skipped with its own
                // subtree: `ran build` on Linux must not run a Windows-only
                // packaging step or fail because it is not there.
                if !platform::applies(&ranfile.targets[dep].os) {
                    continue;
                }
                dfs(dep, ranfile, visited, stack, order)?;
            }
        }

        stack.remove(current);
        order.push(current.to_string());
        Ok(())
    }

    let mut stack = HashSet::new();
    dfs(name, ranfile, &mut visited, &mut stack, &mut order)?;

    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::commands::builtin::ran::ranfile::types::RanTarget;
    use std::collections::HashMap;

    #[test]
    fn test_resolve_order_simple() {
        let mut targets = std::collections::HashMap::new();
        targets.insert(
            "build".to_string(),
            RanTarget {
                deps: vec!["lint".to_string()],
                cmd: "echo build".to_string(),
                os: Vec::new(),
                good: String::new(),
                bad: String::new(),
                comment: String::new(),
            },
        );
        targets.insert(
            "lint".to_string(),
            RanTarget {
                deps: vec![],
                cmd: "echo lint".to_string(),
                os: Vec::new(),
                good: String::new(),
                bad: String::new(),
                comment: String::new(),
            },
        );
        let rf = Ranfile {
            vars: HashMap::new(),
            env: HashMap::new(),
            targets,
        };

        let order = resolve_order("build", &rf).unwrap();
        assert_eq!(order, vec!["lint", "build"]);
    }

    const ENV_GRAPH: &str = r#"
[env]
NTC_RAN_SCOPE_TEST = "on"

[targets.standalone]
deps = []
cmd = "echo standalone"

[targets.build]
deps = ["standalone"]
cmd = "echo build"
"#;

    fn ranfile_fixture(body: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::write(dir.path().join("NTCRANFILE.toml"), body).expect("write ranfile");
        dir
    }

    #[test]
    fn dry_run_reports_the_plan_without_running_anything() {
        let dir = ranfile_fixture(ENV_GRAPH);
        let mut calls = 0;
        let ok = run_target("build", dir.path(), true, &mut |_, _| {
            calls += 1;
            Ok(true)
        })
        .expect("dry run");
        assert!(ok);
        assert_eq!(calls, 0, "dry run executed a command");
    }

    #[test]
    fn env_entries_are_scoped_to_the_run() {
        const KEY: &str = "NTC_RAN_SCOPE_TEST";
        std::env::remove_var(KEY);
        let dir = ranfile_fixture(ENV_GRAPH);

        let mut seen = Vec::new();
        run_target("build", dir.path(), false, &mut |_, _| {
            seen.push(std::env::var(KEY).ok());
            Ok(true)
        })
        .expect("run");

        assert_eq!(seen, vec![Some("on".to_string()), Some("on".to_string())]);
        assert!(
            std::env::var(KEY).is_err(),
            "[env] leaked into the caller's environment"
        );
    }

    #[test]
    fn test_resolve_order_missing_dep() {
        let mut targets = std::collections::HashMap::new();
        targets.insert(
            "build".to_string(),
            RanTarget {
                deps: vec!["nonexistent".to_string()],
                cmd: String::new(),
                os: Vec::new(),
                good: String::new(),
                bad: String::new(),
                comment: String::new(),
            },
        );
        let rf = Ranfile {
            vars: HashMap::new(),
            env: HashMap::new(),
            targets,
        };

        assert!(resolve_order("build", &rf).is_err());
    }

    const HOOKS_GRAPH: &str = r#"
[targets.build]
deps = ["lint"]
cmd = "echo build"
good = "echo good"
bad = "echo bad"

[targets.lint]
deps = []
cmd = "echo lint"
good = "echo lint-good"
bad = "echo lint-bad"

[targets.standalone]
deps = []
cmd = "echo standalone"
good = "echo standalone-good"
"#;

    /// A platform tag this build can never be: tests run on Windows and Linux
    /// CI, so the "other" platform is chosen at compile time.
    fn foreign_os() -> &'static str {
        if cfg!(windows) {
            "linux"
        } else {
            "windows"
        }
    }

    fn platform_fixture() -> (tempfile::TempDir, &'static str) {
        let foreign = foreign_os();
        let body = format!(
            "[targets.build]\r\ndeps = [\"package\"]\r\ncmd = \"echo build\"\r\n\r\n\
             [targets.package]\r\ndeps = []\r\nos = [\"{}\"]\r\ncmd = \"echo package\"\r\n",
            foreign
        );
        (ranfile_fixture(&body), foreign)
    }

    #[test]
    fn a_target_for_another_platform_is_skipped_with_its_dependencies() {
        let (dir, _) = platform_fixture();
        let (calls, ok) = run_with("build", dir.path(), |_| true);

        assert!(ok, "the build target itself is not scoped");
        assert_eq!(calls, vec!["echo build"], "a foreign dependency ran: {calls:?}");
    }

    #[test]
    fn running_a_foreign_target_is_refused() {
        let (dir, _) = platform_fixture();
        let mut calls = 0;
        let ok = run_target("package", dir.path(), false, &mut |_, _| {
            calls += 1;
            Ok(true)
        })
        .expect("a refusal is not an error");

        assert!(!ok, "a foreign target must not report success");
        assert_eq!(calls, 0, "a foreign target executed its command");
    }

    #[test]
    fn a_typo_in_os_is_refused_even_when_it_names_no_platform() {
        let dir = ranfile_fixture(
            "[targets.build]\r\ndeps = []\r\nos = [\"winows\"]\r\ncmd = \"echo build\"\r\n",
        );
        let mut calls = 0;
        let ok = run_target("build", dir.path(), false, &mut |_, _| {
            calls += 1;
            Ok(true)
        })
        .expect("a refusal is not an error");

        assert!(!ok);
        assert_eq!(calls, 0, "a target with a misspelled os ran");
    }

    #[test]
    fn skipped_dependencies_are_collected_once() {
        let (dir, foreign) = platform_fixture();
        let ranfile = parse(dir.path()).expect("ranfile");
        let skipped = skipped_deps("build", &ranfile);

        assert_eq!(skipped.len(), 1, "{skipped:?}");
        assert_eq!(skipped[0].0, "package");
        assert_eq!(skipped[0].1, foreign);
    }

    /// Run `target` with a fake executor, returning the commands it ran and
    /// the overall result.
    fn run_with(
        target: &str,
        dir: &Path,
        mut decide: impl FnMut(&str) -> bool,
    ) -> (Vec<String>, bool) {
        let mut calls = Vec::new();
        let ok = run_target(target, dir, false, &mut |cmd, _| {
            calls.push(cmd.to_string());
            Ok(decide(cmd))
        })
        .expect("run");
        (calls, ok)
    }

    #[test]
    fn good_hook_runs_after_the_requested_target_succeeds() {
        let dir = ranfile_fixture(HOOKS_GRAPH);
        let (calls, ok) = run_with("build", dir.path(), |_| true);

        assert!(ok);
        assert_eq!(calls, vec!["echo lint", "echo build", "echo good"]);
        assert!(
            !calls.iter().any(|cmd| cmd == "echo lint-good"),
            "a dependency carried its own good hook: {calls:?}"
        );
    }

    #[test]
    fn bad_hook_runs_when_a_dependency_fails() {
        let dir = ranfile_fixture(HOOKS_GRAPH);
        let (calls, ok) = run_with("build", dir.path(), |cmd| cmd != "echo lint");

        assert!(!ok);
        assert_eq!(calls, vec!["echo lint", "echo bad"]);
        assert!(
            !calls.iter().any(|cmd| cmd == "echo lint-bad"),
            "a dependency carried its own bad hook: {calls:?}"
        );
    }

    #[test]
    fn bad_hook_runs_when_the_requested_target_fails() {
        let dir = ranfile_fixture(HOOKS_GRAPH);
        let (calls, ok) = run_with("build", dir.path(), |cmd| cmd != "echo build");

        assert!(!ok);
        assert_eq!(calls, vec!["echo lint", "echo build", "echo bad"]);
    }

    #[test]
    fn bad_hook_runs_when_the_executor_errors() {
        let dir = ranfile_fixture(HOOKS_GRAPH);
        let mut calls = Vec::new();
        let result = run_target("build", dir.path(), false, &mut |cmd, _| {
            calls.push(cmd.to_string());
            if cmd == "echo lint" {
                return Err(anyhow::anyhow!("boom"));
            }
            Ok(true)
        });

        assert!(result.is_err());
        assert_eq!(calls, vec!["echo lint", "echo bad"]);
    }

    #[test]
    fn a_failed_good_hook_fails_the_run_without_running_bad() {
        let dir = ranfile_fixture(HOOKS_GRAPH);
        let (calls, ok) = run_with("build", dir.path(), |cmd| cmd != "echo good");

        assert!(!ok);
        assert_eq!(calls, vec!["echo lint", "echo build", "echo good"]);
        assert!(
            !calls.iter().any(|cmd| cmd == "echo bad"),
            "good failure is not a target failure: {calls:?}"
        );
    }

    #[test]
    fn standalone_when_run_directly_carries_its_own_hooks() {
        let dir = ranfile_fixture(HOOKS_GRAPH);
        let (calls, ok) = run_with("standalone", dir.path(), |_| true);

        assert!(ok);
        assert_eq!(calls, vec!["echo standalone", "echo standalone-good"]);
    }
}
