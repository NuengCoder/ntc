# Plugin architecture (2.5.1)

Status: **implemented in 2.5.1.** The `plugin` command, the on-disk store, the
trust/enable gate, direct exported commands and the stdio JSON-RPC runtime all
ship in this release. For user-facing usage, installation and a plugin-author
walkthrough, see [plugins-guide.md](../plugins-guide.md).

- Command: `src/shell/commands/builtin/plugin/{mod,help,completion}.rs`
- Host: `src/shell/commands/plugin/{mod,manifest,registry,execute,store,runtime,complete}.rs`
- Built-in registry: `src/shell/commands/registry_data.rs`
- Dispatch: `src/shell/commands/mod.rs`

---

## 1. Why out-of-process

Plugins are executables speaking **JSON-RPC 2.0 over stdio**, not native Rust
dynamic libraries.

- Rust has no stable ABI; a `cdylib` plugin would break on compiler upgrades.
- A subprocess boundary works for Rust, Python, Go, Node and shell wrappers.
- A crash, hang or panic in a plugin cannot take down the shell.
- Timeouts, output limits and Ctrl-C propagation are straightforward across a
  pipe boundary.

A WASM tier may be added later for sandboxed plugins. It must reuse the same
manifest and command contract.

## 2. Direct commands and resolution

Every plugin command keeps its namespaced form:

```text
ntc plugin <plugin-id> <command> [args...]
```

A trusted, enabled and unchanged plugin also exports commands with
`export = true` (the default) under their bare name:

```text
ntc fetch <args...>
```

Both spellings use the same execution path and trust checks, so they produce
the same output and exit status. `export = false` keeps a command namespaced
only. `plugin` is a normal built-in command name, so it stays reserved.

Resolution order for a typed line is:

`alias` → tutorial guard → built-in registry → trusted plugin direct name →
`*.ntc` script → `cmd_fallback`.

Built-ins always win. A direct name that collides with a built-in or a user
alias is rejected before trust is recorded, and two enabled plugins may not
export the same name: the later registration is rejected atomically, so none of
its commands enter the registry. Only enabled plugins contribute direct names,
so untrusting, modifying or disabling a plugin removes those names immediately
on the next registry reload.

## 3. Store layout

```text
<config>/ntc/plugins/               (NTC_CONFIG_HOME overrides <config>)
  <id>/
    plugin.toml                     manifest
    plugin.state.toml               trust + enabled state (host-written)
    <entry>                         plugin executable
  project-trust.toml                host-side approval for project plugins

<project>/.ntc/plugins/             (discovered upwards from the shell cwd)
  <id>/
    plugin.toml                     manifest
    <entry>                         plugin executable
```

`plugin.state.toml`:

```toml
enabled = true
trusted_hash = "9f…"   # SHA-256 of the manifest text (CRLF normalized) at trust time
```

`plugin install <dir|git-url> [--sha256 <hash>]` copies a directory into the
store (excluding any state file) and leaves it **untrusted**. Git URLs
(`https://`, `git@`, `ssh://`, `file://`, `*.git`) are cloned shallowly first.
With `--sha256`, the manifest bytes are hashed before anything is copied and a
mismatch aborts the install. `plugin remove <id>` deletes the user-store
directory; project plugin files must be removed from the repository.

Project plugins are discovered from `.ntc/plugins` in the current directory or
its nearest ancestor. They are never auto-loaded: `plugin trust <id>` records
the manifest hash in `project-trust.toml` under the host config, keyed by the
canonical project path, so a repository cannot ship its own approval.

## 4. Manifest

One TOML manifest per plugin directory, parsed by `PluginManifest::parse`.

```toml
id = "com.example.hello"
name = "Hello"
version = "0.1.0"
abi = 1
entry = "hello-plugin.exe"
description = "Example plugin"

[commands.greet]
summary = { en = "Greet someone", th = "ทักทาย", zh = "…", lo = "…" }
usage = "greet <name>"
subcommands = []
flags = ["--loud"]
export = true
completion = "auto"
```

| Field | Required | Rule |
| --- | --- | --- |
| `id` | yes | Reverse-DNS: ≥2 dot-separated labels, lowercase ASCII letters/digits/`-`/`_` |
| `name` | yes | Non-empty display name |
| `version` | yes | Non-empty plugin version |
| `abi` | yes | Must equal `HOST_ABI` (currently `1`) |
| `entry` | yes | Non-empty relative path; may not escape the plugin directory |
| `description` | no | Defaults to empty |
| `commands` | no | Bare command name → command |

Each command needs a non-empty `summary` map and `usage`. Optional fields:

| Field | Default | Rule |
| --- | --- | --- |
| `subcommands` | `[]` | Static completion hints |
| `flags` | `[]` | Static completion hints |
| `export` | `true` | Expose the bare name as a top-level command; exported names must match `[a-z][a-z0-9_-]*` |
| `completion` | `"auto"` | `auto` (manifest hints plus filesystem fallback), `none` (manifest hints only), `dynamic` (manifest hints plus the live `command/complete` callback, no filesystem fallback) |

Both the manifest and each command use `deny_unknown_fields`, so typos are
hard errors.

`entry` is resolved against the plugin directory at trust/run time and is
rejected when absolute or when it contains `..`.

## 5. Trust, enable and the registry

`plugin::reload()` scans the store, keeps manifests whose status is
`enabled`, and registers them in the process-wide `PluginRegistry`.

| Status | Meaning |
| --- | --- |
| `untrusted` | No hash recorded (fresh install or after `untrust`) |
| `modified` | Recorded hash differs from the manifest on disk |
| `disabled` | Trusted and unchanged, but not enabled |
| `enabled` | Trusted, unchanged, enabled — commands can run |

`plugin trust <id>` records the current hash and enables the plugin.
`plugin untrust <id>` clears both. `plugin enable|disable <id>` only work on a
trusted, unchanged user plugin; project plugins are on when trusted and off
when untrusted. Before writing trust state, `plugin trust` rejects an exported
name that collides with a built-in, an existing run alias or another enabled
plugin's direct name; the trust fails without changing any state. Registration
repeats those checks as defense in depth. A user-store plugin wins over a
project plugin with the same id.

The registry is rebuilt on every `plugin …` invocation, so trust changes take
effect immediately.

## 6. Runtime contract

Transport: one JSON-RPC 2.0 request and one response line over the child's
stdio. Plugin stderr is inherited and never parsed as protocol.

Request:

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "command/run",
  "params": {
    "command": "greet",
    "args": "World",
    "cwd": "C:/work",
    "locale": "en",
    "interactive": true,
    "caps": []
  }
}
```

Response:

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "exit_code": 0,
    "stdout": "Hello, World\n",
    "effects": [{ "chdir": "C:/work/sub" }]
  }
}
```

Rules:

- **Allowed effects are explicit:** `chdir`, `set_env` (`{ "name": …, "value":
  … }`), `unset_env` (`"NAME"`). The host applies them after the command
  returns; a plugin cannot mutate the shell's `Navigator`, config or theme
  directly.
- **Timeout:** 60 s, after which the host kills the child. The response is
  capped at 4 MiB.
- **Exit code** feeds `pipeline::mark_failed()`, so plugin failures behave like
  built-in failures in `&&` / `||` chains.
- **Output** is untrusted text: ANSI is stripped when stdout is not a terminal.
  Streaming `output/chunk` notifications and Ctrl-C `command/cancel` are not
  part of this first cut.
- The host reads one response line and terminates a plugin that lingers.

### Dynamic completion

A command with `completion = "dynamic"` may also receive a second method. It
is only sent for an enabled direct command, never for an untrusted, modified or
disabled plugin.

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "command/complete",
  "params": {
    "command": "fetch",
    "line": "fetch https://exa",
    "args": "https://exa",
    "cursor": 17,
    "cwd": "C:/work",
    "locale": "en"
  }
}
```

`line` is the text before the cursor, `cursor` is its byte length, and `args`
is the raw argument string after the command name. The response carries data
only:

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": { "candidates": ["https://example.com", "https://example.org"] }
}
```

Completion runs from the hint path, so it is **cache-first**: the host never
waits for a plugin while drawing a prompt. A fresh cache hit is returned
immediately; a stale hit is returned while a worker refreshes it; a miss
returns only the manifest's static hints and starts a worker, so live values
appear on the next keystroke. The cache is keyed by plugin id, manifest hash,
command, the line prefix before the active word, cwd and locale, holds at most
128 entries, and keeps an answer fresh for 3 seconds. At most 8 completion
workers run at once.

The worker uses a 200 ms timeout (below the 250 ms hard cap), discards stderr,
ignores any `effects`, and silently falls back to the static hints on protocol
errors, crashes, timeouts or a stale trust state. Candidate strings have ANSI
stripped, control characters and newlines rejected, a 512-byte per-candidate
limit and a 100-candidate total limit.

## 7. Security

- Plugins run with the **user's OS permissions**; there is no privilege drop.
- Loading requires explicit `plugin trust <id>` and a matching manifest hash.
- User plugins live under the ntc config directory, one directory per id.
- Project plugins live in the repository's `.ntc/plugins`; trust is stored in
  the host config, never in the project.
- The effect list is the whole mutation surface; there is no sandbox yet.
- Installing copies only regular files and directories (symlinks are
  refused), so a plugin directory cannot pull in outside files.

## 8. Commands

| Command | Action |
| --- | --- |
| `plugin list` | Installed plugins with version, status and command names |
| `plugin info <id>` | Manifest details, path, hash, commands |
| `plugin install <dir\|git-url> [--sha256 <hash>]` | Copy/clone into the store (untrusted), optionally verifying the manifest |
| `plugin remove <id>` | Delete the plugin directory |
| `plugin trust <id>` | Record the hash and enable |
| `plugin untrust <id>` | Clear trust and disable |
| `plugin enable\|disable <id>` | Toggle a trusted, unchanged plugin |
| `plugin run <id> <command> [args...]` | Run a command |
| `plugin <id> <command> [args...]` | Shorthand for `run` |

`plugin <TAB>` offers installed ids alongside the static verbs;
`plugin run <id> <TAB>` and `plugin <id> <TAB>` offer that plugin's commands
from the user store or the current project. Once a command is named, its
manifest's static `subcommands` and `flags` complete for the next argument;
a `-` fragment offers flags only (a subcommand is never completed after one
has been given, since the hint list is flat). Completion reads manifests only —
it never runs or registers a plugin.

Direct commands reuse the same static hints at the root: an enabled plugin's
exported names appear in root completion and command highlighting, and
`fetch <TAB>` completes that command's declared `subcommands` and `flags`.
`completion = "none"` suppresses the generic filesystem fallback so only the
manifest hints are offered; `auto` still appends filesystem candidates;
`dynamic` adds live values from the background `command/complete` cache and
also suppresses files. `help <direct-name>` and `<direct-name> --help` print
the same plugin command help as the namespaced form.

## 9. Limitations of this cut

- Git install requires the `git` executable and installs the repository root;
  a manifest in a subdirectory is not supported.
- Dynamic completion is cache-first: a cache miss shows only static hints for
  that keystroke, and live values arrive on a later keystroke. There is no
  persistent completion worker.
- No capability enforcement beyond the fixed effect list.
