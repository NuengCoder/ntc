# Contributing to ntc

Thanks for wanting to help. ntc is a single Rust crate with a lot of surface area, so
this guide is deliberately concrete: it tells you the exact files to touch, the exact
commands to run, and the traps that will otherwise cost you an afternoon.

If you only read one section, read [§4 Build](#4-build) — `cargo build` alone does not
work in a fresh clone, and that surprises everyone once.

---

## Contents

1. [What kind of contribution](#1-what-kind-of-contribution)
2. [Prerequisites](#2-prerequisites)
3. [Get the source](#3-get-the-source)
4. [Build](#4-build)
5. [Test](#5-test)
6. [Repo layout](#6-repo-layout)
7. [Adding a command](#7-adding-a-command)
8. [Adding a `serve` service](#8-adding-a-serve-service)
9. [Adding a language service](#9-adding-a-language-service)
10. [Adding or changing a translation](#10-adding-or-changing-a-translation)
11. [Code conventions](#11-code-conventions)
12. [Testing conventions](#12-testing-conventions)
13. [Commits and pull requests](#13-commits-and-pull-requests)
14. [Release process](#14-release-process)
15. [Documentation](#15-documentation)
16. [Traps](#16-traps)

---

## 1. What kind of contribution

All of these are welcome:

- **Bug reports** — with the version (`ntc --version`), the OS, the exact line you
  typed, and what happened instead.
- **Small fixes** — typos, wrong help text, a stale doc comment. Send them straight as
  a PR; no issue needed.
- **New commands** — please open an issue first. ntc is deliberately at 118 commands
  and the bar for a new one is "this is a distinct, recurring job", not "this is a
  convenient wrapper". A wrapper is better as a `ral` alias.
- **New `serve` services** — issue first, because each one adds a port and an attack
  surface.
- **Translations** — always welcome, see §10.
- **Platform fixes** — Windows 7 and Termux are the two that break most often.

If you are unsure, open an issue describing what you want to change and why. A short
conversation up front is much cheaper than a rejected 800-line PR.

---

## 2. Prerequisites

| Tool | Version | Why |
|---|---|---|
| Rust | stable | `rust-toolchain.toml` pins `channel = "stable"` |
| Node.js | 20+ | **Required** — the embedded web frontends must be built first |
| npm | bundled with Node | |
| `pkg-config` | any | Linux only, for native dependency discovery |

### Linux system packages

```bash
sudo apt-get install -y build-essential pkg-config libssl-dev \
  libbz2-dev liblzma-dev \
  libclang-dev libpam0g-dev \
  libx11-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxkbcommon-dev
```

`libbz2-dev` and `liblzma-dev` are for archive support; the `libxcb*` set is for X11
clipboard and the QSC hotkey.

`libclang-dev` and `libpam0g-dev` are required by the default `os-login` feature:
`pam-sys` runs `bindgen`, which needs `libclang`, and the build needs the PAM headers.
They cannot be skipped on Linux without switching the feature off (`--no-default-features`).
If `libclang` is not found, point the build at it explicitly:

```bash
export LIBCLANG_PATH=/usr/lib/llvm-14/lib   # adjust to your installed LLVM version
```

> **You do not need ALSA headers.** Earlier versions did, for `nms` playback. Playback
> was removed in 2.5.1, so `libasound2-dev` is no longer required to build ntc.

### macOS

Xcode command line tools (`xcode-select --install`). Nothing else.

### Windows

The MSVC toolchain. For the Windows 7 build specifically you also need the Windows SDK
and nightly Rust — see §14.

---

## 3. Get the source

```bash
git clone https://github.com/NuengCoder/ntc
cd ntc
```

---

## 4. Build

### The frontend comes first

`build.rs` **panics** if the embedded web frontends are missing:

```text
error: ntc_web/dist/index.html is missing — run: cd ntc_web && npm ci && npm run build
```

So the order is always: frontend, then Rust.

```bash
cd ntc_web        && npm ci && npm run build && cd ..
cd ntc_chess_web  && npm ci && npm run build && cd ..
cd ntc_editor_web && npm ci && npm run build && cd ..

cargo build            # debug
cargo build --release  # release
```

### Or use the Makefile

```bash
make          # runs the dependency checks, then cargo build --release
make install  # installs to $PREFIX/bin (default /usr)
```

`make check` verifies that `cargo`/`rustc` exist, that both `dist/index.html` files
exist, that `pkg-config` can see `bzip2` and `liblzma`, and that your glibc is ≥ 2.35.

### First build is slow

`rusqlite` is `bundled` (it compiles SQLite from C), `russh`, `rustls` and the PDF/DOCX
writers are all large. Expect several minutes cold, seconds warm.

### Cargo features

| Feature | Default | Gates |
|---|---|---|
| `image` | on | `dep:image` — image decoding for `image` and `nfe` |
| `os-login` | on | `dep:pam` — PAM password verification in `user login` (Unix only) |

```bash
cargo build --no-default-features                  # minimal
cargo build --features image                       # image, no PAM
```

CI only tests `--all-features`, so a `--no-default-features` build is currently
unverified — if you touch a `#[cfg(not(feature = "image"))]` branch, please build both
ways and say so in the PR.

---

## 5. Test

```bash
cargo test --all-features          # the full suite (2,080+ tests)
cargo test --lib welcome           # one module
cargo test --lib editor::template  # a subtree
```

Two lint jobs exist but are **non-blocking** in CI. Please still run them:

```bash
cargo fmt
cargo clippy --all-targets --all-features
```

### If tests hang or behave oddly

`Config::with_test_config` swaps a process-global singleton and serialises the whole
suite behind one mutex. Tests that touch config are effectively single-threaded, and a
test that panics while holding that mutex will poison it for the rest of the run. Use
`utils::test_support::IsolatedConfigHome` for anything that writes config or files.

---

## 6. Repo layout

```text
src/
├── main.rs        process entry
├── lib.rs         library surface
├── cli/           argv → a shell line
├── shell/         the session: prompt loop, pipeline, registry, commands
└── utils/         engines with no shell dependency

src/shell/commands/
├── mod.rs         dispatch order, tutorial guard, fallback
├── core/          spec.rs · registry.rs · completion.rs · help.rs
├── registry_data.rs   the process-wide Registry
├── builtin/       118 command modules + BUILTIN_SPECS and the help tables
├── support/       engines shared by several commands
└── plugin/        the out-of-process plugin host

docs/              user and developer documentation
packaging/         npm, PyPI, Inno Setup, Win7 build scripts
ntc_web/           React frontend embedded into `serve files`
ntc_chess_web/     React frontend embedded into `serve chess`
ntc_editor_web/    React/Monaco/xterm.js frontend embedded into `serve editor`
patches/termios/   vendored crate patch (Android support)
```

Read [`docs/ntc_250_sd_and_sa.md`](./ntc_250_sd_and_sa.md) before making a structural
change. It explains why the odd parts are odd.

---

## 7. Adding a command

This is the most common contribution, and it is genuinely a five-file job. Worked
example: a command called `frob`.

### Step 1 — create the module

`src/shell/commands/builtin/frob/mod.rs`:

```rust
//! `frob` — one line saying what this does and where the real logic lives.

pub(crate) mod help;

use crate::navigator::Navigator;
use anyhow::Result;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};

pub(crate) fn cmd_frob(args: &str, _nav: &mut Navigator) -> Result<bool> {
    // `args` is the raw remainder of the line — parse it yourself.
    // Return Ok(true) only to ask the shell to exit.
    Ok(false)
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "frob",
    aliases: &[],
    help_topic: Some("frob"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: false,
    non_contextual_aliases: &[],
    complete: &crate::shell::commands::core::completion::EMPTY,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_frob),
};
```

### Step 2 — create the help shim

`src/shell/commands/builtin/frob/help.rs`:

```rust
//! Help section owned by the `frob` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_frob_help_section() {
    print_section(
        "help.frob.title",
        &["help.frob.usage"],
        &[],
        &["help.frob.example1"],
    );
}
```

### Step 3 — register it

In `src/shell/commands/builtin/mod.rs`:

1. Add `pub(crate) mod frob;` to the module list.
2. Add `&frob::SPEC,` to `BUILTIN_SPECS`.
3. Add a `HelpTopic` to `HELP_TOPICS` (alphabetical).
4. Add `"frob"` to `HELP_ORDER`.
5. Add a `(topic, label, i18n_key)` row to `COMPACT_HELP`.

`Registry::new()` will **panic** at first use if you got the name wrong — duplicate,
non-lowercase, or a non-`Builtin` source. That is the check working, not a bug.

### Step 4 — write the help strings

`src/utils/config/lang/en/help/frob.rs`:

```rust
use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.frob.title".into(), "FROB COMMAND:".into());
    m.insert(
        "help.frob.usage".into(),
        "frob <target> ## One line describing it".into(),
    );
    m.insert(
        "help.frob.example1".into(),
        "frob src/ ## A concrete example".into(),
    );
}
```

Then wire the module into `src/utils/config/lang/en/help/mod.rs`. A missing key is not
a crash — it prints the key itself — but it is still a bug.

### Step 5 — completion (optional)

If the command has subcommands or flags, add a `completion.rs` and point
`complete:` at it instead of `EMPTY`.

### Step 6 — test it

```bash
cargo test --all-features
cargo run -- frob something
cargo run            # then: help frob
```

There are golden help tests under `src/shell/help_golden`; if you changed a help
section, they will tell you.

### Where does the logic go?

- **Unique to this command** → keep it in `frob/`, or nest an engine as
  `frob/frob/` if it is large (see `ne/editor/`, `serve/`, `qel/qel/`).
- **Shared with one other command** → `commands/support/`.
- **Pure library, testable without a terminal** → `utils/`.

Do not put business logic in the command module *and* in a support module. Pick one.

---

## 8. Adding a `serve` service

Each service needs four coordinated edits, and the tests enforce that they stay in
sync.

1. **A module** under `src/shell/commands/builtin/serve/<name>.rs` with a
   `run(args: &str, nav: &mut Navigator) -> Result<bool>`.
2. **A row** in `SERVICES` in `serve/service.rs`:

   ```rust
   ServeServiceSpec {
       id: "frob",
       service: ServeService::Frob,
       row_key: "serve.row.frob",
       label_key: "serve.label.frob",
       run: frob::run,
   },
   ```

3. **An enum variant** `ServeService::Frob` in the config model.
4. **A config slot** in `ServeConfig` — add a constructor to the
   `serve_service_defaults!` list in `src/utils/config/mod.rs` with a port no other
   service uses (`ServeServiceConfig { port, bind }` comes from `serve_config_at`, which
   always sets `127.0.0.1`; keeping every default on loopback means a new service is
   never LAN-reachable until the user passes `--bind`). The macro also generates the
   serde default, so configs written before your service existed still get its port
   instead of falling back to `files`' one.

Then copy the accept loop from a small existing service (not `files.rs`, which is the
big one). It is:

```rust
let listener = TcpListener::bind(&addr)?;
listener.set_nonblocking(true)?;
let shutdown = Arc::new(AtomicBool::new(false));
init_ctrlc_handler();
register_shutdown_flag(shutdown.clone());
while !shutdown.load(Relaxed) {
    match listener.accept() {
        Ok((stream, _)) => { std::thread::spawn(move || handle_connection(stream, …)); }
        Err(e) if e.kind() == ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(200)),
        Err(e) => print_warning(…),
    }
}
```

Yes, this loop is duplicated in every service — that is known debt, not something to
work around. Use `support::net::http` for responses (`respond`, `json_ok`,
`json_error`, `parse_auth`, `parse_query`) rather than hand-writing headers.

Finally, add the id to the completion root for `serve`. A test asserts it matches the
`SERVICES` table.

---

## 9. Adding a language service

`ne` has no LSP and no trait. A language is three plain modules plus one branch.

```text
ne/<lang>/lexicon.rs   keywords, types, builtin names
ne/<lang>/extract.rs   symbols found in the buffer
ne/<lang>/hover.rs     what to show above the cursor
```

Then in `editor/complete.rs`: add an `is_<lang>_active()` check next to `mql_active()`
and branch to your extractor. Mirror the shape of `ne/mql/` — that is the reference
implementation, and `ne/ntc/` is the small one to copy from.

---

## 10. Adding or changing a translation

Four packs: `src/utils/config/lang/{en,th,lo,zh}/`.

1. Add the key to `en` first. English is the source of truth.
2. Add the same key to `th`, `lo`, `zh`. If you cannot translate, copy the English
   text — a wrong-but-present string is better than a raw key.
3. If the key is one users must never see untranslated, add it to `REQUIRED_KEYS` in
   `src/utils/config/lang/mod.rs`. The test will then fail if any pack is missing it.

Users can also override individual keys at
`<config>/ntc/lang/<code>.ntc_lang` (TOML, flattened on top of the built-in map). Do
not use that mechanism for built-in fixes — fix the pack.

---

## 11. Code conventions

**Match the file you are in.** The codebase is consistent within modules and
inconsistent between them; the local style always wins.

Specifics that matter:

- **`pub(crate)`, not `pub`.** Almost nothing in `src/` is part of the public API.
- **Command handlers** are `fn(&str, &mut Navigator) -> anyhow::Result<bool>`. The
  `bool` means "exit the shell", nothing else.
- **Report failure with `print_error`, not `println!`.** `print_error` sets the
  pipeline's failure flag; `println!` silently reports success to `&&` and `||`.
- **Never `unwrap()` on user input or I/O.** `expect()` with a reason is acceptable for
  genuinely impossible states.
- **i18n everything user-visible.** `t!("some.key")` or `t!("some.key", arg)`. Hard-coded
  English strings in output are a review comment.
- **Respect `cfg` gates.** If you touch clipboard, PDF/DOCX/XLSX, or PAM, check the
  Android block in `Cargo.toml` — the dependency is simply not there.
- **No new `unsafe` without a comment** explaining the invariant.
- **Do not add dependencies casually.** Every crate is a build-time and binary-size
  cost on five platforms, and some of them must still work on Windows 7. Say why in the
  PR description.

---

## 12. Testing conventions

- Unit tests live in a `#[cfg(test)] mod tests` at the bottom of the file, or in a
  sibling `tests.rs` when the module is large (`ne/editor/core/tests.rs`).
- Use `tempfile` for anything touching the filesystem.
- Use `test_support::IsolatedConfigHome` for anything touching config.
- Prefer testing behaviour over internals. A test that asserts on an exact string
  should say why that string matters.
- If you fix a bug, add the test that would have caught it.

---

## 13. Commits and pull requests

### Commits

Short imperative subject, then a body explaining *why*:

```text
Remove the ALSA requirement from install

nms play was removed in 2.5.1, so the runtime dependency check no longer
needs libasound. Only the status message still mentioned it.
```

### Pull requests

Include:

- **What changed** and why, in one paragraph.
- **How you verified it** — the commands you ran, and on which platform.
- **Anything you could not test** — say so. "Untested on Windows" is fine; silence is
  not.
- **Screenshots or a pasted terminal transcript** for anything visual.

### Before you push

```bash
cargo fmt
cargo clippy --all-targets --all-features
cargo test --all-features
```

All three are expected to be clean, even though CI will not fail you on the first two.

### What reviewers will look for

1. Does it belong in ntc at all (see §1)?
2. Does it reuse `support/` or `utils/` instead of copying?
3. Are the failure paths correct (`print_error`, no `unwrap`)?
4. Is it translated?
5. Does it break Windows 7 or Android? (Check any new dependency's platform support.)
6. Are the docs updated?

---

## 14. Release process

**Read this before tagging.** CI does *not* build everything.

### What CI builds

- `x86_64-apple-darwin` and `aarch64-apple-darwin` — macOS only
- a `cargo build --release` smoke test

### What is built by hand

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-pc-windows-msvc`
- `aarch64-win7-windows-msvc` (custom target JSON)
- `aarch64-linux-android` (Termux)

Asset filenames must match `packaging/npm/scripts/install.js` **exactly** or
`npm install -g @nuengcoder/ntc` will 404.

### Windows 7 build

```bash
packaging/build_win7amd.cmd
```

This needs nightly Rust, `-Zbuild-std`, a vendor-specific target, and
`RUSTFLAGS=--cfg getrandom_backend="windows_legacy"`. After linking,
`packaging/fix_win7_imports.py` patches the PE import table
(`combase.dll` → `ole32.dll`) because newer Windows SDKs resolve `CoTaskMemFree` to a
Win8+ DLL.

**Any new dependency that imports a Win8+ API silently breaks the Win7 build** — there
is no compile-time signal, only a runtime failure on a machine you probably do not
have. If you add a dependency, check its platform support.

### Checklist

1. Bump `Cargo.toml` version.
2. Update `CHANGELOG.md`.
3. Rebuild both frontends before any `cargo build --release`.
4. Build and upload the hand-built assets with the exact expected filenames.
5. Tag; the release workflow collects, publishes, and signs.
6. `sign-release.yml` adds `SHA256SUMS` and keyless cosign bundles.
7. PyPI wheels go through `maturin`; npm through `packaging/npm`.

---

## 15. Documentation

| Document | Audience |
|---|---|
| `README.md` (+ `.zh`, `.th`, `.lo`) | first contact |
| `docs/ntc_2_5_0_explain.md` | users — what everything does |
| `docs/ntc_250_sd_and_sa.md` / `.html` | developers — why and how it is built |
| `docs/architecture/plugins.md` | plugin authors |
| `docs/plugins-guide.md` | writing a plugin |
| `docs/architecture/users.md` | OS account management |
| `CHANGELOG.md` | what changed, per version |
| `help <command>` in-app | always the most current reference |

When you change behaviour, update **the in-app help and the explain doc at minimum**.
`help` is generated from the same table dispatch uses, so it cannot drift — but the
markdown can, and has. If you find a stale document, fixing it is a welcome PR on its
own.

---

## 16. Traps

Things that will cost you time if nobody tells you.

1. **`cargo build` fails in a fresh clone.** The frontends are not built. See §4.
2. **`Registry::new()` panics on startup.** You registered a duplicate or non-lowercase
   name, or set a `source` other than `CommandSource::Builtin`. That is the validation
   working.
3. **Your command reports success when it failed.** You used `println!` for the error
   instead of `print_error`.
4. **A piped command produces nothing.** It is probably not reading
   `stdin::read_to_string()`. See an existing filter such as `head` for the pattern.
5. **Your output has stray `Executing: …` lines.** You printed outside the
   `QuietGuard` while a stage was being captured.
6. **The editor ghost-draws after a layout change.** You changed geometry without
   calling `mark_all_dirty()`; the dirty range is a single contiguous span, not a set.
7. **A config test hangs.** The config mutex was poisoned by an earlier panic, or your
   test is not using `IsolatedConfigHome`.
8. **`cargo test` takes forever.** `rusqlite` bundled + the full tree; use
   `cargo test --lib <module>` while iterating.
9. **Android breaks.** You touched clipboard, PDF/DOCX/XLSX, or PAM without a
   `cfg(not(target_os = "android"))` gate.
10. **`src/cli/completions/*` look wrong.** They are stale and referenced by nothing.
    Do not "fix" them as part of an unrelated PR; deleting them is a separate change.
11. **`docs/complete_ntc_v_2_4_9_doc.md` disagrees with the code.** It is stale
    (113 vs 118 commands, and it claims plugins are unimplemented). Trust the code and
    `ntc_250_sd_and_sa.md`.

---

## Questions

Open an issue. If you are stuck on a build problem, include the output of:

```bash
ntc --version      # if you have a working binary
rustc --version
node --version
cargo build 2>&1 | tail -40
```

Thanks for contributing.
