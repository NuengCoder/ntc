// src/utils/teleport.rs
use crate::config::Config;
use crate::navigator::{clear_screen_if_auto, Navigator};
use crate::output::{print_error, print_info, print_success};
use crate::session::SessionState;
use crate::shell::show_nav_view;
use crate::t;
use crate::utils::theme::style::{ShellRole, ThemeColorize};
use anyhow::Result;
use std::collections::VecDeque;
use std::io::{self, Write};
use std::path::PathBuf;

const MAX_STACK_SIZE: usize = 50;

/// Reserved command names that cannot be used as teleport names
const RESERVED_NAMES: &[&str] = &[
    "add", "jump", "list", "rm", "cls", "help", "tp", "back", "history", "clear",
];

/// Teleport manager for handling savepoints
pub struct TeleportManager;

impl TeleportManager {
    /// Record a directory in the teleport history stack (used by `cd` and
    /// every jump). Consecutive duplicates are collapsed.
    pub fn remember_location(path: PathBuf) {
        let mut session = SessionState::write_global();
        let mut deque: VecDeque<PathBuf> = session.nav_stack.drain(..).collect();
        // Don't push duplicate consecutive entries
        if deque.back() != Some(&path) {
            deque.push_back(path);
            while deque.len() > MAX_STACK_SIZE {
                deque.pop_front();
            }
        }
        session.nav_stack = deque.into();
        drop(session);
        SessionState::save_global();
    }

    /// Pop from navigation stack to get previous directory
    fn pop_from_stack() -> Option<PathBuf> {
        let mut session = SessionState::write_global();
        let mut deque: VecDeque<PathBuf> = session.nav_stack.drain(..).collect();
        let popped = deque.pop_back();
        session.nav_stack = deque.into();
        drop(session);
        SessionState::save_global();
        popped
    }

    /// Get the current stack without modifying it
    pub fn get_stack() -> Vec<PathBuf> {
        SessionState::read_global().nav_stack.clone()
    }

    /// Clear the navigation stack
    pub fn clear_stack() {
        let mut session = SessionState::write_global();
        session.nav_stack.clear();
        drop(session);
        SessionState::save_global();
        print_success(&t!("teleport.history_cleared"));
    }

    /// Validate if a name can be used as a teleport savepoint
    pub fn validate_name(name: &str) -> bool {
        let name_lower = name.to_lowercase();
        !RESERVED_NAMES.contains(&name_lower.as_str()) && !name_lower.is_empty()
    }

    /// Get all teleports from config (always global only)
    pub fn get_all() -> std::collections::HashMap<String, PathBuf> {
        Config::read_global().teleports.clone()
    }

    pub fn get_path(name: &str) -> Option<PathBuf> {
        let teleports = Self::get_all();
        teleports.get(&name.to_lowercase()).cloned()
    }

    /// Resolve `@name[/rest...]` to a concrete path: longest-prefix
    /// savepoint match, remaining segments joined onto its root.
    /// `@tp` alone resolves the root; `@tp/` tolerates the trailing slash.
    /// Returns `None` when no savepoint prefix matches (or the spec has no
    /// `@` prefix / an empty name). Pure lookup — callers own errors.
    pub fn resolve_subpath(spec: &str) -> Option<PathBuf> {
        let rest = spec.strip_prefix('@')?;
        let trimmed = rest.trim_matches('/');
        if trimmed.is_empty() {
            return None;
        }
        let teleports = Self::get_all();
        // Exact full match first (keeps slash-containing names working).
        if let Some(root) = teleports.get(&trimmed.to_lowercase()) {
            return Some(root.clone());
        }
        // Then strip trailing `/segments` until a savepoint matches.
        let mut prefix = trimmed;
        while let Some(pos) = prefix.rfind('/') {
            prefix = &prefix[..pos];
            if prefix.is_empty() {
                return None;
            }
            if let Some(root) = teleports.get(&prefix.to_lowercase()) {
                let tail = trimmed[prefix.len()..].trim_start_matches('/');
                if tail.is_empty() {
                    return Some(root.clone());
                }
                return Some(root.join(tail));
            }
        }
        None
    }

    pub fn show_current_tree(nav: &Navigator) {
        show_nav_view(nav);
    }

    /// Add or update a teleport savepoint (always global)
    pub fn add(name: &str, path: PathBuf) -> Result<()> {
        let name_lower = name.to_lowercase();

        if !Self::validate_name(&name_lower) {
            print_error(&t!("teleport.invalid_name", name));
            return Ok(());
        }

        // Drop the WRITE guard before printing: print_success() reads
        // Config (via ThemeManager::ansi_enabled) and std RwLock deadlocks
        // on WRITE->READ re-acquire on the same thread.
        let old_path = {
            let mut cfg = Config::write_global();
            let old_path = cfg.teleports.insert(name_lower.clone(), path.clone());
            cfg.save();
            old_path
        };

        if let Some(old) = old_path {
            print_success(&t!(
                "teleport.updated",
                name_lower,
                old.display(),
                path.display()
            ));
        } else {
            print_success(&t!("teleport.added", name_lower, path.display()));
        }

        Ok(())
    }

    /// Add current directory as teleport
    pub fn add_current(nav: &Navigator, name: &str) -> Result<()> {
        let path = nav.current_path().to_path_buf();
        Self::add(name, path)
    }

    /// After a teleport: the interactive shell keeps the jump message and
    /// tree; a one-shot `ntc tp …` prints only the new path so
    /// `cd "$(ntc tp work)"` works from any shell.
    fn announce_jump(nav: &Navigator, name: &str) {
        if crate::shell::helpers::print_one_shot_path(nav) {
            return;
        }
        clear_screen_if_auto();
        print_success(&t!("teleport.jumped", name, nav.display_path()));
        Self::show_current_tree(nav);
    }

    /// Jump to a teleport savepoint by name (pushes current location to stack)
    pub fn jump_by_name(nav: &mut Navigator, name: &str) -> Result<()> {
        let name_lower = name.to_lowercase();
        let teleports = Self::get_all();

        if let Some(path) = teleports.get(&name_lower) {
            // Push current location to stack before teleporting
            Self::remember_location(nav.current_path().to_path_buf());

            nav.go_to(path)?;
            Self::announce_jump(nav, &name_lower);
            Ok(())
        } else {
            print_error(&t!("teleport.not_found", name));
            Ok(())
        }
    }

    /// Jump to a teleport savepoint by index (1-based)
    pub fn jump_by_index(nav: &mut Navigator, index: usize) -> Result<()> {
        let teleports = Self::get_all();
        let mut teleports_vec: Vec<(String, PathBuf)> = teleports.into_iter().collect();
        teleports_vec.sort_by(|a, b| a.0.cmp(&b.0));

        if index == 0 || index > teleports_vec.len() {
            print_error(&t!("teleport.invalid_index", index, teleports_vec.len()));
            return Ok(());
        }

        let (name, path) = &teleports_vec[index - 1];

        // Push current location to stack before teleporting
        Self::remember_location(nav.current_path().to_path_buf());

        nav.go_to(path)?;
        Self::announce_jump(nav, name);
        Ok(())
    }

    /// Teleport back to previous location (undo last teleport)
    pub fn teleport_back(nav: &mut Navigator) -> Result<()> {
        if let Some(prev_path) = Self::pop_from_stack() {
            if prev_path.exists() {
                nav.go_to(&prev_path)?;
                clear_screen_if_auto();
                print_success(&t!("teleport.teleported_back", nav.display_path()));

                // Push the current location onto stack again? No, that would create a loop.
                // The user can use `tpb` again to go back further in history.
                Self::show_current_tree(nav);
            } else {
                print_error(&t!("teleport.prev_gone", prev_path.display()));
                print_info(&t!("teleport.removing_from_history"));
                // Try again with next entry
                Self::teleport_back(nav)?;
            }
        } else {
            print_info(&t!("teleport.no_history_first"));
        }
        Ok(())
    }

    /// Show teleport history (navigation stack)
    pub fn show_history() -> Result<()> {
        let stack = Self::get_stack();

        if stack.is_empty() {
            print_info(&t!("teleport.no_history_start"));
            return Ok(());
        }

        println!();
        println!(
            "{}",
            "==================================================".cyan()
        );
        println!("{}", t!("teleport.history_title").cyan().bold());
        println!(
            "{}",
            "==================================================".cyan()
        );

        for (i, path) in stack.iter().enumerate() {
            let marker = if i == stack.len() - 1 {
                " ← current?"
            } else {
                ""
            };
            println!(
                "  {}. {}{}",
                (i + 1).to_string().yellow(),
                path.display().to_string().dimmed(),
                marker.dimmed()
            );
        }
        println!();
        println!("{}", t!("teleport.tpb_hint").green());
        println!("{}", t!("teleport.clear_hint").dimmed());

        Ok(())
    }

    /// List all teleport savepoints (global only)
    pub fn list() -> Result<()> {
        let teleports = Self::get_all();

        if teleports.is_empty() {
            print_info(&t!("teleport.no_savepoints_yet"));
            return Ok(());
        }

        println!();
        println!(
            "{}",
            "==================================================".cyan()
        );
        println!("{}", t!("teleport.list_title").cyan().bold());
        println!(
            "{}",
            "==================================================".cyan()
        );

        let mut sorted: Vec<(String, PathBuf)> = teleports.into_iter().collect();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));
        let tp_name_color = crate::utils::theme::ThemeManager::current()
            .shell
            .role(ShellRole::TpLsTpName);

        for (i, (name, path)) in sorted.iter().enumerate() {
            println!(
                "  {}. {} -> {}",
                (i + 1).to_string().yellow(),
                tp_name_color.paint_ansi(name),
                path.display().to_string().dimmed()
            );
        }
        println!();
        println!("{}", t!("teleport.jump_hint").green());
        println!("{}", t!("teleport.back_hint").dimmed());

        Ok(())
    }

    /// Interactive menu (global only)
    pub fn interactive_menu(nav: &mut Navigator) -> Result<()> {
        let teleports = Self::get_all();

        if teleports.is_empty() {
            print_info(&t!("teleport.no_savepoints_yet"));
            return Ok(());
        }

        println!();
        println!(
            "{}",
            "==================================================".cyan()
        );
        println!("{}", t!("teleport.menu_title").cyan().bold());
        println!(
            "{}",
            "==================================================".cyan()
        );

        let mut sorted: Vec<(String, PathBuf)> = teleports.into_iter().collect();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));

        for (i, (name, path)) in sorted.iter().enumerate() {
            println!(
                "  {}. {} -> {}",
                (i + 1).to_string().yellow(),
                name.blue(),
                path.display().to_string().dimmed()
            );
        }

        println!("  {}", t!("teleport.cancel_opt").red());
        println!("  {}", t!("teleport.back_opt").cyan());
        println!("  {}", t!("teleport.history_opt").cyan());
        println!();
        print!("{} ", t!("teleport.choose_prompt", sorted.len()).green());
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input == "0" || input.is_empty() {
            println!("{}", t!("teleport.teleport_cancelled").dimmed());
            return Ok(());
        }

        if input == "b" || input == "B" {
            return Self::teleport_back(nav);
        }

        if input == "h" || input == "H" {
            return Self::show_history();
        }

        match input.parse::<usize>() {
            Ok(num) if num > 0 && num <= sorted.len() => {
                let (name, path) = &sorted[num - 1];
                Self::remember_location(nav.current_path().to_path_buf());
                nav.go_to(path)?;
                Self::announce_jump(nav, name);
            }
            Ok(_) => {
                print_error(&t!("teleport.invalid_index", input, sorted.len()));
            }
            Err(_) => {
                print_error(&t!("teleport.invalid_input_interactive", input));
            }
        }

        Ok(())
    }

    /// Remove a teleport savepoint by name
    pub fn remove_by_name(name: &str) -> Result<()> {
        let name_lower = name.to_lowercase();
        // Drop WRITE guard before printing (print_* re-reads Config).
        let was_removed = {
            let mut cfg = Config::write_global();
            let was_removed = cfg.teleports.remove(&name_lower).is_some();
            if was_removed {
                cfg.save();
            }
            was_removed
        };

        if was_removed {
            print_success(&t!("teleport.removed", name_lower));
        } else {
            print_error(&t!("teleport.not_found", name));
        }

        Ok(())
    }

    /// Remove a teleport savepoint by index (1-based)
    pub fn remove_by_index(index: usize) -> Result<()> {
        let teleports = Self::get_all();
        let mut teleports_vec: Vec<(String, PathBuf)> = teleports.into_iter().collect();
        teleports_vec.sort_by(|a, b| a.0.cmp(&b.0));

        if index == 0 || index > teleports_vec.len() {
            print_error(&t!("teleport.invalid_index", index, teleports_vec.len()));
            return Ok(());
        }

        let (name, _) = &teleports_vec[index - 1];
        Self::remove_by_name(name)
    }

    /// Rename a teleport savepoint
    pub fn rename(old_name: &str, new_name: &str) -> Result<()> {
        let old_lower = old_name.to_lowercase();
        let new_lower = new_name.to_lowercase();

        if !Self::validate_name(&new_lower) {
            print_error(&t!("teleport.invalid_name", new_name));
            return Ok(());
        }

        // Mutate under WRITE, then drop guard before any print (print_*
        // re-reads Config and would deadlock on WRITE->READ re-acquire).
        enum RenameOutcome {
            OldNotFound,
            NameExists,
            Renamed(PathBuf),
        }
        let outcome = {
            let mut cfg = Config::write_global();

            if !cfg.teleports.contains_key(&old_lower) {
                RenameOutcome::OldNotFound
            } else if cfg.teleports.contains_key(&new_lower) {
                RenameOutcome::NameExists
            } else {
                match cfg.teleports.remove(&old_lower) {
                    Some(path) => {
                        cfg.teleports.insert(new_lower.clone(), path.clone());
                        cfg.save();
                        RenameOutcome::Renamed(path)
                    }
                    None => RenameOutcome::OldNotFound,
                }
            }
        };

        match outcome {
            RenameOutcome::OldNotFound => {
                print_error(&t!("teleport.not_found", old_name));
            }
            RenameOutcome::NameExists => {
                print_error(&t!("teleport.name_exists", new_name));
                println!("{}", t!("teleport.jump_hint").dimmed());
            }
            RenameOutcome::Renamed(path) => {
                print_success(&t!(
                    "teleport.renamed_with_path",
                    old_lower,
                    new_lower,
                    path.display()
                ));
            }
        }

        Ok(())
    }

    /// Clear all teleport savepoints (with confirmation)
    pub fn clear_all() -> Result<()> {
        let teleports = Self::get_all();

        if teleports.is_empty() {
            print_info(&t!("teleport.no_savepoints_to_clear"));
            return Ok(());
        }

        println!();
        print!("{} ", t!("teleport.clear_confirm").yellow());
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim().to_lowercase();

        if input == "y" || input == "yes" {
            {
                let mut cfg = Config::write_global();
                cfg.teleports.clear();
                cfg.save();
            }
            print_success(&t!("teleport.all_cleared"));
        } else {
            println!("{}", t!("teleport.clear_cancelled").dimmed());
        }

        Ok(())
    }

    /// Get count of savepoints
    pub fn count() -> usize {
        Self::get_all().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn cfg_with(tp1: &str, tp2: &str) -> Config {
        let mut cfg = Config::default();
        cfg.teleports.insert("tp1".to_string(), PathBuf::from(tp1));
        cfg.teleports.insert("tp2".to_string(), PathBuf::from(tp2));
        cfg
    }

    #[test]
    fn resolve_subpath_roots_and_subpaths() {
        Config::with_test_config(cfg_with("/t/one", "/t/two"), || {
            assert_eq!(
                TeleportManager::resolve_subpath("@tp1"),
                Some(PathBuf::from("/t/one"))
            );
            // Case-insensitive, trailing slash tolerated.
            assert_eq!(
                TeleportManager::resolve_subpath("@TP1/"),
                Some(PathBuf::from("/t/one"))
            );
            assert_eq!(
                TeleportManager::resolve_subpath("@tp1/file.txt"),
                Some(PathBuf::from("/t/one/file.txt"))
            );
            assert_eq!(
                TeleportManager::resolve_subpath("@tp1/sub/dir"),
                Some(PathBuf::from("/t/one/sub/dir"))
            );
        });
    }

    #[test]
    fn resolve_subpath_rejects_unknown_and_bare() {
        Config::with_test_config(cfg_with("/t/one", "/t/two"), || {
            assert_eq!(TeleportManager::resolve_subpath("@ghost"), None);
            assert_eq!(TeleportManager::resolve_subpath("@ghost/file.txt"), None);
            assert_eq!(TeleportManager::resolve_subpath("@"), None);
            assert_eq!(TeleportManager::resolve_subpath("tp1"), None);
            assert_eq!(TeleportManager::resolve_subpath(""), None);
        });
    }

    #[test]
    fn resolve_subpath_prefers_longest_match() {
        let mut cfg = Config::default();
        cfg.teleports
            .insert("a/b".to_string(), PathBuf::from("/slash"));
        cfg.teleports.insert("a".to_string(), PathBuf::from("/a"));
        Config::with_test_config(cfg, || {
            // Exact slash-name still resolves on its own.
            assert_eq!(
                TeleportManager::resolve_subpath("@a/b"),
                Some(PathBuf::from("/slash"))
            );
            // With a tail, the longest prefix wins over `a` + `b/c`.
            assert_eq!(
                TeleportManager::resolve_subpath("@a/b/c"),
                Some(PathBuf::from("/slash/c"))
            );
        });
    }
}
