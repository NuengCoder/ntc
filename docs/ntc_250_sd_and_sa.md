# ntc 2.5.1 — System Design & System Architecture

**Project:** ntc (Navigate · Toolkit · Center)
**Version:** 2.5.1
**Crate:** `ntc` — one binary, one library (`Cargo.toml`)
**Scale:** 1,600 Rust files, 26,347 lines under `src/`, 118 built-in commands
**Platforms:** Windows (x86_64, arm64, and a Windows 7 build), Linux (x86_64, aarch64),
macOS (x86_64, arm64), Android/Termux (arm64)

---

## 0. About this document

This document has two halves and they answer two different questions.

**Part I — System Design** answers *why ntc is built the way it is*: the goals, the
constraints that were not negotiable, the handful of load-bearing decisions, and what
each decision cost. Read this if you are deciding whether to change something
structural.

**Part II — System Architecture** answers *how the running system is put together*:
components, call chains, data flow, persistence, concurrency, and where the extension
points are. Read this if you are about to add a command, a service, or a platform.

Neither half is a user manual. For "what can I type", see
[`ntc_2_5_0_explain.md`](./ntc_2_5_0_explain.md). For "how do I land a patch", see
[`CONTRIBUTING.md`](./CONTRIBUTING.md).

> **Note on accuracy.** Every claim here was read out of the code, not out of an
> earlier document. Two previously published documents are now stale and should not
> be trusted where they disagree with this one:
> `docs/complete_ntc_v_2_4_9_doc.md` says "113 built-in commands" (it is 118) and
> says `commands/plugin/` is "empty in 2.5.1" (it is 2,413 lines of working
> out-of-process plugin host).

---

## 1. System at a glance

ntc is a **single-binary shell and toolkit**. Launched with no arguments it is an
interactive shell with a modal text editor, a file explorer, a plugin host and an
embedded HTTP server. Launched with arguments it is a one-shot command runner that
speaks the same language as the shell.

```text
                    ┌──────────────────────────────────────────────┐
                    │              one process: ntc                │
                    │                                              │
  argv ────────────►│  cli      → routing, re-quoting, exit code   │
                    │                                              │
  terminal ────────►│  shell    → prompt loop, editor, pipeline    │
                    │                                              │
  TCP ─────────────►│  serve    → 13 HTTP services                 │
                    │                                              │
                    │  utils    → config, nav, session, search, …  │
                    └──────────────────────────────────────────────┘
```

The single most important structural fact: **there is exactly one command table.**
Dispatch, `help`, tab completion, ghost hints, contextual help, and user-alias name
validation all read the same `CommandSpec` registry. This is the design's centre of
gravity, and most of the architecture follows from it.

---

# Part I — System Design

## 2.1 Design goals

These are the goals the code actually optimises for, inferred from what it does
consistently rather than from what a README claims.

| # | Goal | How the code pursues it |
|---|---|---|
| G1 | **One binary, zero runtime dependencies** | Everything is statically linked except the OS. `rusqlite` is `bundled`, TLS is `rustls`, SSH is pure-Rust `russh`, archives are pure-Rust `zip`/`tar`/`xz2`/`sevenz-rust`. |
| G2 | **The shell is the product** | `ntc <cmd>` does not take a shortcut: it runs the *same* `execute_command_with_status` the prompt loop runs, including alias expansion, heredocs and plugins. |
| G3 | **Add a command without touching four tables** | `CommandSpec` + `BUILTIN_SPECS`. One module, one line. |
| G4 | **Work on old and unusual terminals** | ASCII fallback, colour override detection, no true-colour requirement, keyboard handling that accepts both folded and unfolded Shift. |
| G5 | **Never block the prompt** | Network checks, git status, plugin completion, and the update check all run off-thread. |
| G6 | **Degrade, never crash** | Missing config keys fall back per-field via `serde(default)`, missing i18n keys return the key, plugin failures become exit codes. |

## 2.2 Constraints that shaped the design

Four constraints explain most of the "unusual" code in the tree.

**C1 — Windows 7 must run the arm64/x64 builds.**
Windows 7 lacks `GetSystemTimePreciseAsFileTime` (Win8+) and
`ProcessPrng`/`bcryptprimitives.dll` (Win10+). It also lacks
`ActivateAudioInterfaceAsync`/mmdevapi, which is why audio *playback* was removed
outright rather than made optional — see `Cargo.toml`'s comment on `rodio`, and
`nms/mod.rs`. The build compensates with a vendor-specific target, `-Zbuild-std`, and
a post-link PE import-table patch (`packaging/fix_win7_imports.py`) that rewrites
`combase.dll` → `ole32.dll`.

**C2 — Android/Termux has no clipboard, no PAM, no PDF/DOCX/XLSX.**
146 `target_os = "android"` gates across 34 files. `arboard`, `printpdf`,
`docx-rs`, `rust_xlsxwriter` and `pam` are simply not in the dependency graph on
Android. Even the vendored `patches/termios` crate exists only to add
`target_os = "android"` to upstream `termios`'s `cfg` list so it compiles there.

**C3 — The shell is a string interpreter, but the OS gives you `argv`.**
`ntc cp a b` arrives as three strings. The shell wants one string. That mismatch is
the entire reason `quote_argv` exists (Part II §3.5) and the reason `-c` exists as an
escape hatch that skips the lossy reconstruction.

**C4 — Terminals are hostile.**
Ctrl+`;` may or may not arrive as `:` depending on terminfo; Shift+H may arrive as a
bare `H` with no SHIFT modifier flag. The editor's answer is to accept both spellings
everywhere (`(true, _, _, KeyCode::Char(':')) | (true, _, _, KeyCode::Char(';'))`)
rather than trust modifier flags.

## 2.3 The three-layer model

```text
┌─────────────────────────────────────────────────────────────────────┐
│ cli/         "what did the user ask the executable to do?"          │
│              argv parsing · re-quoting · --here/-p/-n/-c · exit code │
└───────────────────────────────┬─────────────────────────────────────┘
                                │ one-directional: cli → shell
┌───────────────────────────────▼─────────────────────────────────────┐
│ shell/       "how does a session work?"                             │
│              prompt loop · pipeline · registry · 118 commands ·      │
│              editor · serve · plugins · hinter · help                │
└───────────────────────────────┬─────────────────────────────────────┘
                                │ one-directional: shell → utils
┌───────────────────────────────▼─────────────────────────────────────┐
│ utils/       "what shared engines exist?"                           │
│              config · navigator · session · search · theme ·         │
│              backup · watcher · paths · terminal                     │
└─────────────────────────────────────────────────────────────────────┘
```

The dependency arrow never reverses. `utils/` knows nothing about the shell, which is
what makes it testable without a terminal. `cli/` holds no shell state — it builds a
`Navigator` and hands it over.

`src/lib.rs` additionally re-exports 13 `utils` modules at the crate root "as a
compatibility layer", so `crate::config::Config` and `crate::utils::config::Config`
both resolve. That is deliberate debt, documented in the file itself, not an accident.

## 2.4 Design principle 1 — one registry, many consumers

**The decision.** A command is described once, by a `static CommandSpec`, and
collected into `BUILTIN_SPECS`. Everything that needs to know about commands reads
that table.

```rust
pub(crate) struct CommandSpec {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub help_topic: Option<&'static str>,
    pub flags: FlagPolicy,              // HelpIsHelp | CommandOwnsHelp
    pub contextual: bool,
    pub non_contextual_aliases: &'static [&'static str],
    pub complete: &'static CompletionSpec,
    pub subcommand_highlight: bool,
    pub source: CommandSource,
    pub run: Handler,
}
```

**Why.** The file header of `builtin/mod.rs` states the motivation plainly: before
this framework, dispatch, help and completion each kept their own name list and
drifted apart. A single table makes drift impossible — a command either exists
everywhere or nowhere.

**What it buys.** The registry also answers "is this name taken?", which is how user
aliases (`ral`) and plugin-exported command names are prevented from shadowing a
builtin. `Registry::new()` panics on a duplicate name, a non-lowercase name, or a
non-`Builtin` source, so the table is validated the first time anything touches it.

**What it costs.** The registry is immutable after `OnceLock` initialisation. Anything
that needs a *dynamic* command — plugins — cannot live in it. That is why plugins get a
parallel registry (Part II §3.11) instead of the `CommandSource::Plugin` variant the
comments promise.

## 2.5 Design principle 2 — thin commands, shared engines

**The decision.** A command module owns its argument parsing and its output, and
nothing else. Any logic two commands could share moves to `commands/support/` or
`utils/`.

```text
builtin/head/           ~40 lines: parse args, call support::text, print
builtin/cp/             ~60 lines: parse args, call support::file_ops
builtin/qel/qel/        ~6,000 lines: a complete awk — because it is genuinely unique
commands/support/       text · codec · file_ops · igcare · todo · report_* · net · fmt
utils/                  config · search · theme · backup · explorer · navigator
```

**Why.** 118 commands in one binary is only maintainable if each one is small. The
split is enforced socially, not mechanically: there is no trait that forces it.

**The escape hatch.** Commands with a real engine nest it one level deeper inside
their own folder rather than polluting `support/`:
`ne/editor/`, `nfe/nfe/`, `serve/`, `ndb/ndb/`, `ntpkg/ntpkg/`, `deadlock/deadlock/`,
`skill/skill/`. This keeps the command module thin while letting the engine be
thousands of lines.

**What it costs.** The boundary between "support" and "utils" is judgement, and it has
not always been applied consistently — `explorer` state lives in `utils/explorer.rs`
while `serve` state lives inside the command folder.

## 2.6 Design principle 3 — a string-in, string-out shell

**The decision.** The unit of execution is a *line*, not a token vector. Every handler
receives the raw remainder of the line as `&str` and parses it itself.

```rust
fn cmd_head(args: &str, nav: &mut Navigator) -> anyhow::Result<bool>
```

**Why.** Three reasons, in order of importance:

1. It lets each command own its own quoting rules. `qel -F , 'BEGIN {print $1}'` and
   `nsheet data.csv --filter age>30` cannot both be served by one generic argv splitter
   — the first needs shell-like quotes, the second needs `>` to *not* be a redirect.
2. It keeps the pipeline tokenizer simple: it only has to find *operators*, not
   understand command arguments.
3. It makes the fallback to OS commands (`cmd.exe /S /C`, `sh -c`) trivial — the
   remainder is already the string those shells want.

**What it costs.** No structured argument type, no generated `--help` from the signature,
and each command re-implements flag parsing. The `FlagPolicy` field on `CommandSpec`
exists only to paper over one consequence: whether `<cmd> -h` should print help or be
passed through as data.

## 2.7 Design principle 4 — capture by redirect, not by trait

**The decision.** To capture a pipeline stage's output, ntc **swaps the process's
stdout handle** to a temp file, runs the stage, restores the handle, and reads the file.

```rust
pub fn with_captured_output_bytes<F: FnOnce()>(f: F) -> Vec<u8> {
    let tmp = capture_tmp_path();               // temp_dir()/ntc_capture_<pid>_<seq>.txt
    let guard = StdoutGuard::new();             // save the handle / dup(1)
    redirect_stdout_to(&file);                  // SetStdHandle / dup2(file, 1)
    f();
    std::io::stdout().flush();
    drop(guard);                                // restore
    std::fs::read(&tmp).unwrap_or_default()
}
```

**Why.** It is the only approach that captures *everything* — `println!`, the `colored`
crate, and child processes that inherited the handle — losslessly and without changing
118 function signatures. The alternative (a `Write` sink threaded through every handler)
would be cleaner but is a whole-tree refactor.

**What it costs.** Four real costs, all visible in the code:

- a temp file per captured stage,
- a process-global mutation that is **not thread-safe** (a `serve` connection thread
  printing concurrently would be captured),
- stderr is not captured, so errors travel by a different channel,
- ANSI has to be stripped afterwards by `strip_ansi_bytes`, a hand-written
  CSI/OSC/DCS/SOS/PM/APC stripper.

The failure channel is the same style of compromise: `pipeline::FAILED` is a global
`AtomicBool` set as a side effect of `print_error`. Which means **printing is control
flow** — and any command that reports failure with `println!` instead of `print_error`
silently reports success to `&&` and `||`.

## 2.8 Design principle 5 — process-global singletons for process state

**The decision.** Config, session state, the plugin registry, the heredoc queue and
virtual stdin are all process-global (`LazyLock<RwLock<…>>`, `OnceLock`, `thread_local!`),
not passed down through a context object.

**Why.** The handler signature is `fn(&str, &mut Navigator) -> Result<bool>`. There is no
context struct to hang state on, and changing the signature means touching all 118
commands. Globals are the cheapest way to add shared state without that refactor.

**What it costs.** Two documented incidents are baked into the code as warnings:

- `globals.rs` documents a real pthreads deadlock caused by a setter calling
  `save_global()` while holding the write lock (it takes a read lock on the same
  thread). The locking discipline is now *documented*, not enforced.
- `Config::with_test_config` serialises the entire test suite through one `Mutex<()>`
  because it swaps a process-global singleton, so config-touching tests are effectively
  single-threaded.

## 2.9 Design principle 6 — one binary, every platform

**The decision.** Ship the same feature set everywhere, and where a platform genuinely
cannot support a feature, make it a compile-time absence with a clear runtime message
rather than a runtime `if`.

| Capability | Windows | Linux | macOS | Android |
|---|---|---|---|---|
| Clipboard image paste | yes | yes | yes | no (`cfg(not(android))`) |
| PDF / DOCX / XLSX export | yes | yes | yes | no |
| PAM password verification | n/a | yes (`os-login`) | yes | no |
| SSH / SFTP (`nssh`) | yes | yes | yes | yes |
| Embedded HTTP server | yes | yes | yes | yes |
| Image display (`image`) | yes | yes | yes | yes |

Only two Cargo features exist: `image` (gates `dep:image`) and `os-login` (gates `dep:pam`).
Everything else is `cfg(target_os)`.

**What it costs.** The `cfg` surface is wide (146 Android gates, 139 macOS gates) and
the no-`image` build path is dead code in practice — CI runs `--all-features` only.

## 2.10 Design decisions and their trade-offs

| # | Decision | Alternative rejected | Reason | Accepted cost |
|---|---|---|---|---|
| D1 | Hand-written HTTP/1.1 over `TcpListener` | axum / hyper / tiny_http | No async runtime in the core, no extra tree, full control of range/chunk logic | 10 copies of the same accept loop |
| D2 | Thread-per-connection, non-blocking accept + 200 ms poll | tokio task per connection | tokio is already a dependency only for SSH; keep it a leaf | Thread explosion under load; 200 ms shutdown latency |
| D3 | `Vec<String>` line buffer in the editor | rope / gap buffer / piece table | Trivial correctness, trivial undo, trivial tab sync | O(lines) clone per snapshot; O(line len) per keystroke on long lines |
| D4 | Whole-buffer undo snapshots | command/delta log | Undo is always correct, multi-cursor is free | Bounded depth (`undo_depth`, default 200) × full buffer memory |
| D5 | Single contiguous dirty row range for rendering | per-row dirty bitset | Simple, one comparison, no allocation | Overdraw when two distant rows change |
| D6 | Out-of-process plugins over JSON-RPC/stdio | in-process dylib / WASM | No stable Rust ABI; language-agnostic; crash isolation; timeout-able | No streaming, no cancellation, ~ms spawn cost per call |
| D7 | `fn`-pointer `SERVICES` table for `serve` | a `Service` trait | No allocation, no vtable, trivially testable 1:1 against an enum | No shared base implementation — loop code is duplicated |
| D8 | Statically linked SQLite (`bundled`) | system SQLite | Works on Win7/Android with no install step | Longer builds, larger binary |
| D9 | `rustls` for TLS, `russh` for SSH | OpenSSL, libssh2 | No system TLS/SSH dependency; cross-compiles | Larger binary; must track pure-Rust crates for CVEs |
| D10 | i18n as a flat `HashMap<String,String>` built at startup | compile-time `rust-i18n` / `gettext` | Runtime language switch, user `.ntc_lang` overrides | String keys, no compile-time check; a typo shows the key |
| D11 | Global singletons instead of a context object | `CommandContext` passed to every handler | No 118-signature refactor | Deadlock risk, test serialisation, thread-safety holes |
| D12 | Alias expansion *before* tokenisation, per pipeline segment | expand inside each command | Aliases can expand *into* pipelines | A 5-iteration fixpoint loop and a second expansion pass for scripts |

---

# Part II — System Architecture

## 3.1 Component map

```text
                          ┌──────────────┐
   argv ─────────────────►│  cli/run.rs  │─── (bool start_shell, i32 code) ──┐
                          └──────┬───────┘                                   │
                                 │ run_shell_command_line                    │
                                 ▼                                           ▼
                    ┌────────────────────────┐              ┌────────────────────────┐
                    │ execute_command_with_  │◄─────────────│ shell/entry.rs         │
                    │ status                 │              │  rustyline prompt loop │
                    └───────────┬────────────┘              │  hinter · highlighter  │
                                │                           │  watcher · idle hint   │
              ┌─────────────────┼─────────────────┐         └────────────────────────┘
              ▼                 ▼                 ▼
      ┌──────────────┐  ┌──────────────┐  ┌──────────────┐
      │ pipeline.rs  │  │ registry     │  │ cmd_fallback │
      │ tokenize →   │  │ resolve →    │  │ @tp · math · │
      │ parse → run  │  │ Handler::run │  │ OS command   │
      └──────┬───────┘  └──────┬───────┘  └──────────────┘
             │                 │
             │                 ├─► builtin/<cmd>/        (118 commands)
             │                 ├─► plugin::direct()      (parallel registry)
             │                 └─► scr::run_direct()     (.ntc scripts)
             ▼
      ┌──────────────────────────────────────────────────────────┐
      │ utils/ : config · navigator · session · search · theme ·  │
      │          backup · watcher · paths · output · terminal     │
      └──────────────────────────────────────────────────────────┘
```

## 3.2 Source tree map

```text
src/
├── main.rs                  process entry, terminal init, rayon sizing
├── lib.rs                   library surface + flat compat re-exports
├── cli/                     argv → a shell line
│   ├── run.rs               routing, quote_argv, explicit_command
│   ├── helpers.rs           --help screen, spawn a new terminal
│   └── completions/         static bash/fish/ps1/zsh scripts (STALE — see §3.16)
├── shell/
│   ├── entry.rs             the interactive loop (~945 lines)
│   ├── pipeline.rs          tokenizer, operator parser, executor, capture glue
│   ├── stdin.rs             thread-local virtual stdin
│   ├── alias.rs             ral expansion (2,761 lines — a language)
│   ├── commands/
│   │   ├── mod.rs           dispatch order, tutorial guard, fallback
│   │   ├── core/            spec · registry · completion · help types
│   │   ├── registry_data.rs process-wide OnceLock<Registry>
│   │   ├── builtin/         118 modules + BUILTIN_SPECS/HELP_TOPICS/…
│   │   ├── support/         shared engines (text, codec, file_ops, net, fmt, …)
│   │   └── plugin/          out-of-process plugin host (2,413 lines)
│   ├── help/                compact · full · contextual · golden tests
│   ├── hinter/              ghost text: tree.rs, providers.rs, files.rs
│   ├── ext_complete/        bash/zsh/PowerShell argument completion
│   ├── prompt_highlight.rs  syntax colouring of the typed line
│   ├── idle.rs              dimmed teaching hint
│   └── update_check.rs      background version check
└── utils/
    ├── config/              Config, getters/setters, lang/{en,th,lo,zh}
    ├── navigator.rs         cwd state, @teleport resolution
    ├── session.rs           session.toml, per-directory snapshots
    ├── teleport.rs          savepoints + nav stack
    ├── output/              colour helpers, capture.rs, theme-aware printing
    ├── search.rs fuzzy.rs   name/content search
    ├── theme/               .ntc_theme loading and merging
    ├── explorer.rs          shared tree/size walker
    ├── watcher.rs           notify-based debounced watcher
    ├── backup*.rs           snapshots, diff, manifests
    └── terminal.rs ansi_text.rs frame_log.rs
```

## 3.3 Boot sequence

`main()` does almost nothing itself; the interesting work is in `run()`.

```text
main()                                   src/main.rs:81
├─ [windows] utils::terminal::init()     enable VT sequences / colour detection
├─ run()                                 src/main.rs:8
│  ├─ ThemeManager::ensure_default_themes()
│  ├─ Config::global()                   force-initialise the singleton
│  ├─ if RAYON_NUM_THREADS unset → set it from `config threads` (default 4)
│  └─ cli::run_cli() → (start_shell: bool, exit_code: i32)
├─ if start_shell:
│  ├─ print the rainbow logo (unless config intro_view off)
│  └─ shell::run_shell()
└─ else: std::process::exit(exit_code)
```

Two details worth knowing:

- **`RAYON_NUM_THREADS` is set via the environment, not by building a pool.** The
  comment explains why: rayon's pool is lazy, so commands that never parallelise pay
  for no idle workers.
- **The return tuple is the entire routing decision.** `run_cli` returning
  `(true, 0)` means "now become an interactive shell"; anything else means "this
  process is a command invocation".

## 3.4 Interactive session runtime

`shell::run_shell()` → `run_shell_with_nav()` → `run_classic_shell()`, roughly 945
lines in `entry.rs`.

```text
run_classic_shell
├─ ntpkg PATH injection
├─ plugin::reload()                      build the plugin registry once
├─ Editor::with_config() + key bindings
├─ load history
├─ watcher::start_watcher()              only if config file_watcher_enabled (default off)
└─ loop
   ├─ watcher.poll()                    before the prompt: print a change box
   ├─ rl.readline(prompt)               rustyline, with hinter + highlighter + idle hint
   ├─ expand_command_line_interactive()  ral aliases, up to 5 fixpoint passes
   ├─ execute_command()                 → pipeline or single command
   ├─ watcher.poll()                    after the command: refresh the nav view
   └─ update_path(cwd)                  re-point the watcher
```

Three integrated foreign-shell modes (`ForeignMode::{Ps, Bash, Zsh}`) keep rustyline as
the line editor but hand each line to a persistent host process — that is what
`shell/ext_complete/` completes against.

The loop also writes `OSC 1337;ntc-busy` / `ntc-idle` markers around each command so
that a shell *nested inside the editor's terminal panel* can tell the panel whether a
command is still running. That is how Esc knows to keep the panel visible.

Session restore is skipped in two cases: when `--here`/`-p` set an explicit start
directory, and when `NTC_IN_EDITOR` is set (a nested shell must not clobber the outer
session).

## 3.5 One-shot execution runtime

```text
ntc <cmd> [args…]
└─ cli::run_cli                     src/cli/run.rs:29
   └─ _ arm → quote_argv(args)      re-encode argv boundaries as shell quoting
      └─ run_shell_command_line     src/cli/run.rs:141
         ├─ Navigator::new()
         ├─ plugin::reload()
         ├─ has_heredoc → read_heredocs_stdin()
         ├─ alias::expand_command_line_interactive()
         └─ execute_command_with_status(&expanded, &nav, &None)
            └─ (bool exit_shell, bool success) → exit code 0/1
```

**`quote_argv` is the interesting part.** The shell is a string interpreter; the OS
delivers `argv`. Two rules bridge them:

1. **A single argv element passes through verbatim.** `ntc "cp a b || say failed"` must
   keep `||` as an operator, so it is not quoted.
2. **Multiple elements are each quoted** if they contain whitespace, `"`, `'`, `[`, `<`,
   or are exactly an operator token — then joined with spaces. Escaping is minimal
   (`\` → `\\`, `"` → `\"`).

`-c` / `--command` exists precisely to skip this lossy reconstruction and accept exactly
one argument. That is why it errors on extra arguments rather than joining them.

**`NTC_STAY=1`** makes `run_shell_command_line` fall through into the real shell with the
same `Navigator` — that is what `ntc -n "<cmd>"` does: run the command, then stay.

## 3.6 Pipeline engine

`src/shell/pipeline.rs`, 852 lines, is a hand-written whitespace-sensitive mini-shell.

### 3.6.1 Tokenizer

`tokenize_spans(input) -> Vec<(String, usize, usize)>` is one pass over `char_indices`
with four states:

| State | Entered by | Exit | Notes |
|---|---|---|---|
| `in_double` | `"` | `"` | `\` escapes the next char; **escapes preserved** in the token |
| `in_single` | `'` | `'` | literal until the closing quote |
| `in_bracket` | `[` | `]` | one token regardless of spaces, so `say [x, y]` survives |
| default | — | whitespace flushes | `' '`, `\t`, `\r`, `\n` |

Quotes are kept in the token; `unquote()` strips one matching pair later, per consumer.
Byte spans are returned so the hinter can slice the original line without rebuilding it.
There is **no** variable expansion, glob expansion, or escape processing at this stage —
`$VAR` was already resolved by `alias::expand_env_in_line` before tokenisation.

### 3.6.2 Operators

```rust
const OPERATORS: &[&str] = &["&&", "||", ";", "|", "<", "<<", "<<<", ">", ">>"];
```

An operator counts **only as a standalone token**. This is why `age>30`, `a|b` and
`math 3*4` are data, not syntax. `;` is additionally space-sensitive on both sides.
The one exception is a heredoc: `<<`/`<<<` may be attached to their delimiter and the
tokenizer splits them out specially, so `say <<EOF` → `["say", "<<", "EOF"]`.

### 3.6.3 Parse and execute

```text
parse()        split on && || ;        → Vec<(Option<LogicOp>, Vec<Stage>)>
parse_stages() split each on |         → Stage { cmd, input: InSpec, output: OutSpec }

InSpec  = File(String) | Heredoc(Vec<u8>)
OutSpec = Truncate(String) | Append(String)
```

Execution is **materialised, not streamed**:

```text
run_segment:
  carry = None
  for stage in stages:
      input  = stage.input ? read it : carry
      capture = not last stage  OR  stage has a redirect
      if capture:
          if scr::pipe_refusal(...) → refuse BEFORE running (a script may opt out)
          bytes = with_captured_output_bytes(execute stage)
          clean = strip_ansi_bytes(bytes)
          stage.output ? write to file : carry = clean
      else:
          execute stage directly to the terminal
```

Three consequences that matter to anyone extending this:

- **Each stage runs to completion.** No back-pressure, no streaming, no exit-status pipe.
- **ANSI is stripped between stages** by a hand-written CSI/OSC/DCS/SOS/PM/APC stripper
  (including OSC-8 hyperlinks).
- **A script can refuse to be piped.** `scr::pipe_refusal` reads the script's `set-pipe`
  directive and refuses *before* the stage runs — otherwise the script would execute and
  its output be thrown away.

Input reaches a builtin through a thread-local: `stdin::set_input(bytes)` before the
stage, `stdin::clear()` after. `stdin::take_input()` prefers that buffer and falls back
to piped process stdin. `SCRIPT_MODE` stops an external command from stealing the stdin
the interactive shell is reading script lines from.

### 3.6.4 Where aliases and scripts expand

| Mechanism | Expands | Stage | Depth cap |
|---|---|---|---|
| `ral` aliases | before tokenisation, **per pipeline segment** | `alias::expand_command_line_interactive` | 5 fixpoint passes, 5 recursive levels |
| `.ntc` scripts | inside the `scr` command, one full line at a time | `scr::script::runner` | `MAX_SCRIPT_DEPTH = 8` |
| `$VAR` / `%VAR%` | before tokenisation | `alias::expand_env_in_line` | — |

Alias expansion is pipe-aware (`split_commands` splits on `| && || ;` but deliberately
**not** on redirects, so a filename after `>` is never mistaken for a command) and
happens strictly before the pipeline is parsed for execution. That is what allows an
alias to expand *into* a pipeline.

Scripts re-enter the shell: each line goes through `expand_command_line_interactive`
again and then `execute_command`. So a script is one pipeline stage whose lines are
themselves full command lines. Recursion is broken by forbidding `scr` inside `scr`.

### 3.6.5 Pipe filters are a hint concept, not an executor concept

`PIPE_FILTER_COMMANDS` in `hinter/tree.rs` lists the 14 commands that behave as filters
(`head`, `tail`, `betw`, `skip`, `gs`, `sort`, `rev`, `count`, `trim`, `line`, `encode`,
`qel`, `qur`, `clip`). At **execution** time they are ordinary commands. The list exists
only so completion knows to offer them after a `|` and stop offering them once one is
present.

## 3.7 Command framework

### 3.7.1 Registration

```rust
// builtin/mod.rs — the only command table
pub(crate) static BUILTIN_SPECS: &[&CommandSpec] = &[ &arc::SPEC, &autoup::SPEC, … ];
```

`registry_data.rs` wraps it in a process-wide `OnceLock<Registry>`. `Registry::new()`
validates the table and **panics** on a duplicate name/alias, a non-lowercase name, or a
non-`Builtin` source. Lookup is `to_ascii_lowercase()` + `HashMap`, so dispatch is
case-insensitive.

Four parallel static tables are derived from the same source of truth:

| Table | Consumer |
|---|---|
| `HELP_TOPICS` | `help <topic>`, `<cmd> -h` |
| `HELP_ORDER` | `help --all` ordering |
| `COMPACT_HELP` | bare `help` one-liner list |
| `CONTEXTUAL_HELP` | `<prefix> --help` bespoke handlers |

### 3.7.2 Dispatch order

`execute_single_command` is the authoritative resolution order:

```text
1. split on first space → cmd (lowercased), args (raw remainder)
2. tutorial guard                     block everything except lesson commands
3. `time help|-h` special case
4. contextual --help / -h at any depth
5. legacy `<cmd> -h` → print_topic_help, then plugin help
6. nested-ntc guard when NTC_IN_EDITOR
7. BUILTIN registry resolve → spec.run.run(args, nav)     ← always wins
8. plugin::direct(cmd) → JSON-RPC execute
9. *.ntc script → scr::run_direct
10. cmd_fallback: @teleport → math expression → OS command (cmd /S /C, sh -c)
```

Step 7 precedes step 8 by design: **a plugin can never shadow a builtin**, and `plugin`
itself is a reserved builtin name.

### 3.7.3 Handler contract

```rust
pub(crate) enum Handler { Legacy(fn(&str, &mut Navigator) -> Result<bool>) }
```

`Ok(true)` asks the shell to exit. `Ok(false)` continues. Failure is reported by
`print_error` (which also sets `pipeline::FAILED`) or by returning `Err`. There is no
exit-code type and no writer — see §2.7 for why.

## 3.8 Configuration and persistence architecture

### 3.8.1 Where things live

| What | Path | Honours `NTC_CONFIG_HOME`? |
|---|---|---|
| Global config | `<config_home>/ntc/config.toml` | yes |
| Per-directory config | `./ntconfig.toml` (cwd only, no upward walk) | n/a |
| Session | `<config_home>/ntc/session.toml` | yes |
| Themes | `<config_home>/ntc/themes/*.ntc_theme` | yes |
| Plugin store | `<config_home>/ntc/plugins/<id>/` | yes |
| Language overrides | `<dirs::config_dir()>/ntc/lang/<code>.ntc_lang` | **no** |
| Serve SQLite | `<dirs::config_dir()>/ntc/serve.db` | **no** |
| Backups | `~/.ntc/backups/<project_hash>/bkup_N/` | **no** |
| Undo tree | `~/.ntc/unpd/<project_hash>/` | **no** |

`paths::config_home()` exists because on Windows `dirs::config_dir()` calls the Known
Folder API and ignores both `APPDATA` and `XDG_CONFIG_HOME`, so env-based isolation
silently failed. The rows marked "no" are an unresolved inconsistency — see §3.16.

### 3.8.2 Precedence — what actually happens

The intuitive ladder (defaults → global → local → env → flags) is **not** implemented
as a single merge. The real behaviour:

```text
1. serde defaults            every Config field carries #[serde(default = "…")]
2. config.toml               Config::load(); on any error → Config::new() + warning
3. ntconfig.toml             NEVER merged into Config. Merged per query instead:
       ignore/care  → effective_igcare():  global ∪ local, then locally-cared wins
       aliases/hints→ get_run_aliases_merged(): global then extend(local) → local wins
       env          → get_env_by_source(): session → local → global → OS
4. env vars                  a fixed allow-list, not a generic layer:
                             NTC_CONFIG_HOME, RAYON_NUM_THREADS, NTC_STAY,
                             NTC_IN_EDITOR, NTC_NO_UPDATE_CHECK, NTC_USER_BACKEND,
                             NTC_FRAME_LOG, NO_COLOR, TERM
5. flags                     do not override values; -g/--global selects the
                             write target (local by default inside a project)
```

The consequence: **there is no `Config::effective()`.** A new setting must pick a merge
rule and re-implement it. That is why `globals.rs` is 2,290 lines of
`global_get_*`/`global_set_*` boilerplate.

### 3.8.3 i18n

- One process-wide `LazyLock<RwLock<HashMap<String,String>>>`, keyed by dot-notation.
- Built by flattening nested TOML (`a.b.c → String`).
- Four packs: `en`, `th`, `zh`, `lo`, chosen by `config lang`.
- User overrides: `<config_dir>/ntc/lang/<code>.ntc_lang`, flattened **on top** of the
  built-in map, so a partial file only overrides the keys it mentions.
- **A missing key returns the key itself.** No panic, no `???` — so a typo is visible
  but harmless. A test-only `REQUIRED_KEYS` list guarantees certain keys exist in all
  four packs.

### 3.8.4 Persistence formats

| Artifact | Format | Notes |
|---|---|---|
| `config.toml` | TOML via `toml::to_string_pretty` | also stores teleports, aliases, fake groups, env, math functions |
| `session.toml` | TOML | last dir, nav stack, per-directory editor snapshots capped at 24, **including undo stacks** |
| `ntconfig.toml` | TOML | `Option<T>` everywhere; ignore/care, aliases, env, fake groups |
| themes | `.ntc_theme` (TOML) | merged over a built-in base |
| plugins | `plugin.toml` + `plugin.state.toml` | state = `{enabled, trusted_hash}` |
| backups | `.manifest.json` per snapshot + `index.json` per project | `~/.ntc/backups/<hash>/` |
| deadlock vault | AES-256-GCM, Argon2id key | ACL-protected against deletion; master mirrored to the OS credential store |

## 3.9 Editor subsystem architecture

`ne` (alias `ntceditor`) is a modal editor; `explorer` (alias `nfe`) is a separate file
manager. The editor subtree is ~29,500 lines.

### 3.9.1 Main loop

```text
Editor::run
├─ TerminalGuard::new()                 Drop: raw mode off, cursor show, leave alt screen
├─ EnterAlternateScreen · Hide · EnableMouseCapture · enable_raw_mode
├─ start_file_watcher()
└─ catch_unwind( main_loop )
   └─ loop:
      ├─ theme change?  external file change?  sidebar dir change?
      ├─ sidebar git symbols?  cursor blink?  terminal cursor blink?
      ├─ session auto-save?
      ├─ event::poll(poll_ms)          poll_ms = editor_cfg.poll_rate_ms.min(50)
      └─ dispatch:  focus first (Editor | Run | Terminal), then mode
```

It is a **poll-and-repaint loop**, not an event reactor. `Mode` is a plain enum with 15
variants (`Normal, Insert, InsertMulti, Search, Visual, Command, Help, FileFinder, Gosc,
Jump, Query, Encoding, GitDiff, Gmode, Nfe`). Each `modes/*.rs` file implements one
`handle_*_event`; dispatch is a literal `match`, so adding a mode touches `types.rs` and
`run.rs`. There is no `Mode` trait.

Two special mechanisms live in the loop:

- **Paste batching** — in Insert mode a `Char` press drains further `Char` events with a
  500 µs poll into a buffer, then does one bulk insert. Windows terminals deliver a
  paste as individual key events; without this, pasting a file is quadratic.
- **`after_mode_change()`** — drops multi-cursors when leaving Insert and visual marks
  when leaving Visual.

### 3.9.2 Buffer and undo

```rust
pub(crate) struct Snapshot {
    lines: Vec<String>,          // one String per line — no rope, no gap buffer
    cursor_y: usize,
    cursor_byte: usize,          // byte offset into the line, always char-boundary clamped
    extra_cursors: Vec<CursorPos>,
}
```

Every edit clones the whole buffer into `undo_stack` (bounded by `undo_depth`, default
200), clears `redo_stack`, and every 30th edit writes a crash-recovery snapshot. Undo
restores lines, cursor, extra cursors, then invalidates the syntax cache and marks
everything dirty.

Tabs stay in sync with the editor through a `define_tab!` macro that generates
`Tab::from_editor` / `Tab::apply_to` for a listed set of fields. The macro's comment is
an honest warning: adding a field means editing three places.

### 3.9.3 Rendering

**Diff-based, one buffered write per frame.**

```rust
let mut frame: Vec<u8> = Vec::with_capacity(32 * 1024);
self.render(&mut frame)?;      // render into a Vec, not Stdout
stdout.write_all(&frame)?;
stdout.flush()?;
```

The reason is in the comment: painting straight into `Stdout` (1 KiB line-buffered) let
crossterm flush mid-frame, so a half-painted sidebar could be visible. One write per
frame makes the frame atomic.

Dirty tracking is a **single contiguous row range** (`dirty_start`, `dirty_end`), not a
bitset. A `LayoutSig` (terminal size, scroll, sidebar width, panel state, active tab,
overlay) is compared each frame; if it changed, everything is marked dirty — otherwise
rows drawn under the previous geometry survive as ghost lines.

### 3.9.4 Embedded terminal panel

`portable-pty` for the PTY, `vte` for the escape parser, and a hand-written grid
(`Vec<Vec<TermCell>>`) plus a `VtePerformer` that implements `vte::Perform`.

Notable correctness work: **deferred autowrap** (`pending_wrap`). Dropping overflow
instead made the child's wrapped lines shorter than it believed, so a later `CSI K`
erased the wrong rows. The performer also handles the alternate screen (DECSET
1047/1048/1049), scrollback, and `TermCell` colours as `Option<(u8,u8,u8)>` so "no
colour" means transparent passthrough — which is why a nested ntc shell looks exactly
like a standalone one.

The child is spawned with `NTC_IN_EDITOR=1`, which makes it skip session restore, refuse
to nest, and emit the busy/idle OSC markers described in §3.4.

### 3.9.5 Language services

Two parallel service trees, both plain functions — no LSP server, no trait:

```text
ne/mql/   extract.rs (1,214) · lexicon.rs · hover_simple.rs · hover_detailed.rs · check.rs · dialect.rs
ne/ntc/   extract.rs · lexicon.rs · hover.rs
```

Consumed by `editor/complete.rs` (1,740 lines), which gates on file type and produces
completion entries, signature help (`SigHelpState`) and hover. The master switch is
`Editor.lsp_enabled`, toggled by `Ctrl+N` in Insert or `:lsp`.

**The extension point for a new language** is therefore: add `ne/<lang>/{extract,hover,
lexicon}.rs` exposing the same free functions, then add an `is_<lang>_active()` branch in
`complete.rs`.

## 3.10 Embedded HTTP server architecture

`serve` is the largest architectural surprise in the tree: an HTTP/1.1 server with 19
pluggable services.

```rust
pub(crate) struct ServeServiceSpec {
    pub id: &'static str,                                    // the token after `serve`
    pub service: ServeService,                               // config slot
    pub row_key: &'static str,                               // help row i18n key
    pub label_key: &'static str,                             // showcg label key
    pub run: fn(&str, &mut Navigator) -> Result<bool>,
}
pub(crate) static SERVICES: &[ServeServiceSpec] = &[ … 19 … ];
```

| Service | What it serves | Default bind |
|---|---|---|
| `http-server` | Static directory server | `127.0.0.1:5080` |
| `files` | File browser + upload/download, SQLite index, React frontend | `127.0.0.1:5555` |
| `fake` | Fake-data generator | `127.0.0.1:6115` |
| `git` | Repository browser | `127.0.0.1:7124` |
| `igcare` | Care log | `127.0.0.1:9730` |
| `arc` | Browse/extract archives | `127.0.0.1:10103` |
| `tutorial` | Guided tutorial | `127.0.0.1:12345` |
| `backup` | Backup browser | `127.0.0.1:21315` |
| `mdview` | Markdown viewer | `127.0.0.1:24149` |
| `theme` | Theme preview | `127.0.0.1:24855` |
| `mycom` | Machine dashboard (Sys, Pid, This machine, PATH, startup, env) | `127.0.0.1:27342` |
| `ral` | Run-alias editor | `127.0.0.1:30132` |
| `ran` | Target inspector / dry-run (`--allow-run` on loopback) | `127.0.0.1:30134` |
| `calmath` | Calculator | `127.0.0.1:31239` |
| `config` | Config viewer | `127.0.0.1:34366` |
| `chess` | Playable chess, with an engine and an `--online` lobby | `127.0.0.1:38533` |
| `ndb` | SQLite browser (`--write` to enable mutation) | `127.0.0.1:44200` |
| `deadlock` | Encrypted vault | `127.0.0.1:44444` |
| `network` | HTTP probes, DNS, scans and external tools | `127.0.0.1:45559` |

Every service binds to loopback until the user passes `--bind`, and **each one has its
own port** (`serve_service_defaults!` generates a serde default per service, so an old
config file that predates a service still gets that service's port). Distinct ports keep
two dashboards, or two shells, from colliding on a bind. Ports and binds live in the
per-service `ServeServiceConfig` slots (`serve config`, `config serve <service>`).

There is **no `Service` trait** — each row is a `fn` pointer. Consequently every service
module repeats the same loop:

```text
TcpListener::bind(addr)
listener.set_nonblocking(true)
shutdown = Arc<AtomicBool>
init_ctrlc_handler() + register_shutdown_flag(shutdown)
while !shutdown:
    accept() → thread::spawn(handle_connection)
    WouldBlock → sleep(200ms)
```

HTTP primitives are hand-written in `commands/support/net/http.rs`: `respond`,
`response_bytes`, `write_all_retry` (needed because the accepted stream inherits
non-blocking mode), `reason_phrase`, `parse_auth` (constant-time XOR compare),
`parse_query`/`url_decode` (percent-decode to bytes so multi-byte UTF-8 survives), and
`sanitize_host` (rejects anything that is not a plain authority, so the `/info` page
cannot echo injected markup).

**`--auth`** is HTTP Basic. `/api/*` is protected; `/` stays public so the login page can
load. Because `<a href>` downloads cannot attach headers, `serve files` mints
short-lived (300 s) single-file download tokens.

**Access logging.** `serve files` prints one line per transfer and mutation, prefixed with
the client IP (`UPLOAD`/`DOWNLOAD`/`MKDIR`/`RENAME`/`DELETE`), gated by a `log_transfers`
flag threaded through the handlers so `--quiet` / `--no-log` silences it. `serve git` logs
`IP - METHOD /api/...` for API calls only, keeping the static-asset noise out.

**`--tunnel`** shells out to `cloudflared` — ntc does not implement the tunnel protocol.
**`--share`** is advertisement only: it probes internet reachability, discovers the LAN
IPv4 with the default-route UDP trick (no packet sent), and prints the URL with a
loopback and non-RFC1918 warning. **`--qr`** implies `--share` and renders the URL with
`qrcode`.

## 3.11 Plugin architecture

Out-of-process executables speaking **JSON-RPC 2.0 over stdio**. Full contract in
[`architecture/plugins.md`](./architecture/plugins.md); the architecture in brief:

```text
store:   <config>/ntc/plugins/<id>/{plugin.toml, plugin.state.toml, <entry>}
         <project>/.ntc/plugins/<id>/…          discovered upward from cwd
state:   { enabled: bool, trusted_hash: <sha256 of manifest, CRLF-normalised> }

status:  untrusted → no hash recorded
         modified  → recorded hash ≠ manifest on disk
         disabled  → trusted + unchanged, not enabled
         enabled   → trusted + unchanged + enabled
```

**Trust is host-side.** Project plugins are never auto-loaded, and approval is keyed by
canonical project path in the *host* config — so a repository cannot ship its own
approval. `plugin trust` also rejects any exported name that collides with a builtin, a
run alias, or another enabled plugin's direct name.

**Transport** is one request line in, one response line out:

```text
host → {"method":"command/run", "params":{command,args,cwd,locale,interactive,caps}}
plugin → {"result":{exit_code, stdout, effects:[Chdir|SetEnv|UnsetEnv]}}
```

The host reads the response on a worker thread so a hung plugin cannot block forever
(`DEFAULT_TIMEOUT` 60 s, `COMPLETION_TIMEOUT` 200 ms, `MAX_RESPONSE` 4 MiB). **Effects
are the only mutation surface** — a plugin cannot touch `Navigator`, config or theme.
Exit codes feed `pipeline::mark_failed()`, so plugin failures behave like builtin
failures in `&&` / `||`.

**Architectural consequence:** plugins live in a *parallel* registry
(`PLUGIN_REGISTRY`), not in `BUILTIN_SPECS`, because the builtin registry is immutable
after `OnceLock`. Completion and highlighting merge `plugin::direct_names()` in, so
plugins *appear* alongside builtins without ever entering the table.

## 3.12 Concurrency architecture

| Runtime | Where | Why |
|---|---|---|
| **rayon** | 6 files: content search, tree/size walk, backup hashing, media scan, SSH scan, net scan | Data-parallel work with no I/O ordering requirements |
| **tokio** | 4 files: `nssh` (auth/copy/ssh) and `scan/netscan` | `russh`/`russh-sftp` are tokio-native. A deliberate **leaf** — tokio never touches the shell, pipeline, `serve`, or the editor |
| **std threads** | ~36 sites | Ctrl-C handler, git-status worker, PTY reader, plugin reader, plugin completion workers, HTTP connections, cloudflared reaper, idle hint animator, update check, chess engine |

`RAYON_NUM_THREADS` is set from `config threads` (default 4) only if the user has not
set it — via the environment, so the pool stays lazy.

Shared state is `Arc<Mutex<…>>`, `Arc<AtomicBool>`, `mpsc`, and `thread_local!` for
per-stage state. `std::sync::mpsc` is the default channel — not crossbeam, not tokio
channels.

**The watcher** (`utils/watcher.rs`, `notify` 7, `NonRecursive`) is debounce-based with a
pull API: events accumulate, a 400 ms quiet window collapses them into one
`WatchSummary`, and the shell calls `poll()` once per loop iteration. Display is capped
at `config watch_limit` (default 10). The watcher is off by default.

The editor uses its own watchers, **Windows-only**, with a cross-platform
`(mtime, len)` fingerprint poll as the primary signal — because atomic saves
(write-temp + rename) surface as `Create`/`Remove`, never `Modify`.

## 3.13 Extension points

| To add… | Touch | Constraint |
|---|---|---|
| A builtin command | `builtin/<cmd>/{mod.rs,help.rs}` + one line in `BUILTIN_SPECS` + a `HELP_TOPICS` entry + a `lang/en/help/<cmd>.rs` | `Registry::new` panics on duplicate or non-lowercase names |
| A `serve` service | a module under `serve/` + one row in `SERVICES` + a `ServeService` enum variant + a config slot | Tests enforce the table ↔ enum 1:1 and that completion's root equals the table's ids |
| A language service | `ne/<lang>/{extract,hover,lexicon}.rs` + an `is_<lang>_active()` branch in `complete.rs` | Same free-function shape as `ne/mql` |
| A plugin | a `plugin.toml` + an executable + `plugin install` + `plugin trust` | Export names must not collide with builtins or aliases |
| A theme | a `.ntc_theme` TOML in `<config>/ntc/themes/` | Merged over the built-in base |
| A locale | a `lang/<code>/` pack + a `load()` arm | Must provide the `REQUIRED_KEYS` set |
| A pipeline operator | `OPERATORS`, `parse_stages`, `run_segment` | Must remain a standalone token |

## 3.14 Build and release architecture

**`build.rs` does four things, two of them mandatory:**

1. `build_frontend()` — **panics** if `ntc_web/dist/index.html` or
   `ntc_chess_web/dist/index.html` is missing. Both are `rust-embed`ed, so the Rust build
   hard-depends on a prior `npm run build`. `cargo build` alone is not sufficient.
2. `set_build_hash()` — `git rev-parse --short HEAD` → `BUILD_GIT_HASH`, shown by
   `--version`.
3. `arm64_link_search()` — for arm64 Windows targets, adds the VC and Windows SDK lib
   paths. It cannot be `RUSTFLAGS` because lld-link ignores `LIB` and cargo splits
   `RUSTFLAGS` on whitespace.
4. `embed_windows_icon()` — `winres`, guarded by `target_env ∈ {msvc, gnu}` so
   cross-compiling to Android does not fail.

**Release matrix:**

| Artifact | Built by | Target |
|---|---|---|
| `ntc-v*-macos-x86_64.tar.gz` | CI | `x86_64-apple-darwin` |
| `ntc-v*-macos-aarch64.tar.gz` | CI | `aarch64-apple-darwin` |
| `ntc-v*-linux-x86_64.tar.gz` | **manual** | `x86_64-unknown-linux-gnu` |
| `ntc-v*-linux-aarch64.tar.gz` | **manual** | `aarch64-unknown-linux-gnu` |
| `ntc-v*-windows-x86_64.zip` | **manual** | `x86_64-pc-windows-msvc` |
| `ntc-v*-windows-arm64.zip` | **manual** | `aarch64-win7-windows-msvc` (custom JSON) |
| `ntc-v*-aarch64-linux-android.tar.gz` | **manual** | Termux arm64 only |

CI builds macOS only; the rest are built and uploaded by hand. Asset filenames must
match `packaging/npm/scripts/install.js` exactly or `npm install` 404s. Also published:
PyPI wheels via `maturin`, and npm via `packaging/npm`.

`install` (the curl-able shell installer) checks glibc ≥ 2.35, requires `tar`, and
requires `libbz2.so.1.0` + `liblzma.so.5` at runtime — **not** ALSA, which is no longer
needed now that `nms play` is gone.

## 3.15 Cross-platform strategy

| Target | Strategy |
|---|---|
| Windows 10/11 | `windows-sys` for IpHelper, Ndis, WinSock, Security, Console, DataExchange, Memory, WindowsAndMessaging, Input_KeyboardAndMouse |
| Windows 7 | vendor-specific target + `-Zbuild-std` + `getrandom_backend="windows_legacy"` + post-link PE patch (`combase.dll` → `ole32.dll`) |
| Linux | `x11rb` for X11 clipboard and the QSC hotkey; glibc ≥ 2.35 for the prebuilt binary |
| macOS | `osascript` to spawn a terminal; zsh integration; `sysadminctl`/`dscl` for `user` |
| Android/Termux | no clipboard image, no PAM, no PDF/DOCX/XLSX; `patches/termios` adds `target_os = "android"` |

`patches/termios` is a vendored `termios 0.2.2` whose only meaningful delta is adding
`target_os = "android"` to two `cfg` lists — upstream does not compile on Android.

## 3.16 Known architectural debt

Ordered by how much it constrains future work.

1. **`CommandSource` contradicts the plugin implementation.** `core/spec.rs` says "The
   `Plugin` variant arrives in 2.5.1" — both clauses say 2.5.1, and the variant does not
   exist. `Registry::new` asserts `source == Builtin`. Plugins ship anyway, in a parallel
   registry. **Any architecture doc must state the two-registry design, not the comment.**
2. **Ten copies of the HTTP accept loop.** `SERVICES` is a `fn`-pointer table with no
   trait, so there is nowhere to put the shared loop. Adding a service means copying
   ~40 lines and remembering `init_ctrlc_handler` twice.
3. **stdout capture by temp-file redirect.** Not thread-safe, needs a temp file per
   stage, cannot capture stderr, forces an ANSI-strip pass. Fixing it requires changing
   the handler signature across 118 commands.
4. **Success/failure via a global `AtomicBool`.** Printing is control flow. A command
   that reports failure with `println!` silently reports success.
5. **Very large files.** `serve/chess/mod.rs` 2,805 · `serve/chess/engine.rs` 2,624 ·
   `ne/editor/core/tests.rs` 2,817 · `serve/files.rs` 2,263 · `shell/alias.rs` 2,761 ·
   `utils/config/globals.rs` 2,290. `Editor` has ~70 fields.
6. **`ui` is a registered tombstone.** A full `CommandSpec`, help topic, completion
   module and `HELP_ORDER` entry, whose body prints "removed". It permanently reserves
   the name.
7. **Stale completion assets.** `src/cli/completions/{ntc.bash,ntc.fish,ntc.ps1,ntc.zsh}`
   are referenced by nothing — no `mod`, no `include_str!`, no build step. Their content
   predates the subcommand era and advertises flags that no longer exist
   (`--setO`, `--showcg`, `--generate-completions`, …).
8. **Config path inconsistency.** `NTC_CONFIG_HOME` does not isolate language packs, the
   serve database, the update throttle, or backups (§3.8.1).
9. **Two-tier config with no merge point.** Four different merge rules for four
   different key families; no `Config::effective()`.
10. **Locking discipline documented, not enforced.** `save_global()` still takes a read
    lock, so a future setter calling it inside `write_global()` reintroduces a documented
    deadlock.
11. **Build coupled to npm.** `build.rs` panics without a prebuilt frontend.
12. **Feature-flag coverage is thin but wide.** Only `image` and `os-login`; CI runs
    `--all-features`, so the no-image path is untested.
13. **`src/lib.rs` version comment says v2.3.0** while `Cargo.toml` says 2.5.1.

---

## 4. Quality attributes

| Attribute | Mechanism |
|---|---|
| **Startup latency** | Config singleton initialised once; theme defaults ensured; update check and git status off-thread; rayon pool lazy |
| **Responsiveness** | Plugin completion is cache-first with a 200 ms timeout; the prompt never blocks on a plugin |
| **Fault isolation** | Editor loop wrapped in `catch_unwind`; plugins are separate processes with timeouts; `serve` handler threads panic without killing the listener |
| **Recoverability** | Editor crash snapshots every 30 edits; `backup`/`undo` trees; config reset/restore with a backup offer |
| **Portability** | Statically linked SQLite/TLS/SSH; `cfg`-gated capability matrix; ASCII fallback and colour override |
| **Testability** | `utils/` has no shell dependency; `test_support::IsolatedConfigHome`; golden help tests in `shell/help_golden`; 2,080+ unit tests |

---

## 5. Appendix A — the command surface

118 registered commands. Full catalogue with aliases and subcommands in
[`ntc_2_5_0_explain.md`](./ntc_2_5_0_explain.md).

| Group | Count | Examples |
|---|---|---|
| Shell & session | 8 | `clear` `exit` `help` `version` `run` `tutorial` `mode` `ui`† |
| Navigation | 8 | `cd` `back` `godrive` `gos` `gosc` `fgo` `tp` `tpb` |
| Filesystem & views | 16 | `mkf` `rmd` `cp` `mv` `view` `viewd` `viewf` `views` `size` `txtf` |
| Search & text | 19 | `fs` `ds` `locate` `gs` `qur` `qel` `head` `tail` `betw` `sort` `nprintf` |
| Archives, backup, reports | 4 | `arc` `backup` `report` `fmt` |
| Networking & remote | 10 | `dl` `up` `http` `ping` `trace` `dns` `ipcfg` `scan` `nssh` `serve` |
| Security & encoding | 6 | `deadlock` `encode` `decode` `cvcode` `qr` `smtp` |
| Media & data | 5 | `image` `nms` `ndb` `nsheet` `fake` |
| System & admin | 13 | `sys` `spec` `uptimi` `showenv` `usrpath` `syspath` `user` `doctor` `autoup` `tmprt` `time` `wi` `where` |
| Editor & explorer | 2 | `ne` `explorer` |
| Config, theme, ignore | 13 | `config` `showcg` `opencg` `resetcg` `restorecg` `local` `init` `deinit` `theme` `ignore` `care` `igcare` `igcared` |
| Automation | 7 | `ral` `ran` `scr` `math` `clip` `git` `todo` |
| Packages & environments | 6 | `ntpkg` `ntpx` `plugin` `skill` `py_activate` `py_deactivate` |
| Misc | 1 | `qsc` |

† `ui` is a tombstone that only reports its own removal.

## 6. Appendix B — glossary

| Term | Meaning |
|---|---|
| **Builtin** | A command implemented in-process and registered in `BUILTIN_SPECS` |
| **Teleport (`tp`)** | A named saved directory path; `@name` jumps to it |
| **`ral` alias** | A named command template with `${1}`, defaults and array params |
| **`ran` target** | A task defined in `NTCRANFILE.toml` |
| **`.ntc` script** | A script file interpreted by `scr`, one command per line |
| **QSC** | Quick Command — a global hotkey daemon that captures a line into ntc |
| **Deadlock** | The encrypted password vault; `pass-env` names resolve through it |
| **`pass-env`** | A named secret resolved from the vault by `nssh`/`smtp` |
| **`ntconfig.toml`** | The per-directory config; never merged into the global one |
| **Capture** | Swapping stdout to a temp file to collect a pipeline stage's output |
| **Service** | One of the 13 HTTP backends behind `serve` |
| **Effect** | The only mutation a plugin may request (`Chdir`, `SetEnv`, `UnsetEnv`) |
| **`ntpkg`** | The bundled language-runtime installer |

---

*Generated for ntc 2.5.1. If the code and this document disagree, the code is right —
please send a patch.*
