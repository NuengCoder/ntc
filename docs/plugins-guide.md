# Plugins: user and developer guide

`ntc` plugins are separate executables that expose commands under the `plugin`
namespace and, once trusted, as short top-level commands. This guide covers
everyday use, installation and writing a plugin. The internal design is in
[architecture/plugins.md](architecture/plugins.md).

---

## 1. Using plugins

Plugins are never run implicitly, and they load only after `plugin trust`.
Every plugin command always has a namespaced spelling:

```bash
ntc plugin <plugin-id> <command> [args...]
```

`plugin run <plugin-id> <command> [args...]` is the explicit form. A trusted,
enabled plugin also exposes each command that has `export = true` (the default)
as a top-level name:

```bash
ntc fetch https://example.com
```

Both spellings run the same command with the same trust checks. Built-in
commands and aliases always win, and a short name must be unique across
plugins, so `export = true` can never shadow `ls`, `help` or an alias.

Typical session:

```bash
ntc plugin list
ntc plugin info com.example.hello
ntc plugin trust com.example.hello
ntc fetch https://example.com
ntc plugin com.example.hello greet World   # long form still works
```

`plugin list` shows the id, version, status and commands of every plugin in the
user store, followed by plugins found in the current project's `.ntc/plugins`.
`plugin info <id>` shows the manifest details, install path, manifest hash and
the full command list with usage strings.

### Status and trust

| Status | Meaning |
| --- | --- |
| `untrusted` | Installed or project-local, but never approved (or `untrust` was run) |
| `modified` | The manifest changed after it was trusted |
| `disabled` | Trusted and unchanged, but switched off |
| `enabled` | Trusted, unchanged and runnable |

A fresh install is deliberately untrusted. Review the plugin directory, then:

```bash
ntc plugin trust com.example.hello      # record the current manifest hash and enable
ntc plugin untrust com.example.hello    # revoke approval
ntc plugin enable com.example.hello     # re-enable a trusted, unchanged plugin
ntc plugin disable com.example.hello    # keep it trusted but stop loading it
```

Editing `plugin.toml` after trust changes its hash and marks it `modified`;
run `plugin trust <id>` again after reviewing the change.

### Completion

Tab completion reads the installed manifests without running anything:

- `<TAB>` at the prompt — trusted plugins' exported short names alongside built-ins
- `plugin <TAB>` — installed ids alongside the `plugin` verbs
- `plugin run <id> <TAB>` / `plugin <id> <TAB>` — that plugin's commands
- after a command — the command's declared `subcommands` and `flags`
- after `-` — that command's declared flags only

Short names use the same static hints. With `completion = "auto"` (the
default), NTC's filesystem candidates follow the manifest hints;
`completion = "none"` keeps only the declared hints. `completion = "dynamic"`
also asks the plugin for live values through `command/complete`; because the
request runs in the background, the first keystroke shows static hints and the
live candidates normally appear on the next keystroke. `help <name>` and
`<name> --help` show the plugin command's usage and summary.

### Project plugins

A repository may ship plugins in `.ntc/plugins/<id>/`. `ntc` finds the nearest
`.ntc/plugins` from the current directory upwards. Project plugins are listed
but **do not load until trusted**:

```bash
cd /path/to/project
ntc plugin list                 # shows an untrusted project plugin
ntc plugin trust <id>           # approval is written to the user's ntc config
ntc plugin <id> <command> ...
```

The approval is stored in `<config>/ntc/plugins/project-trust.toml`, keyed by
the project's canonical path — never inside the repository. Copying or moving
the project means trusting it again. `plugin remove` does not delete project
files; delete the plugin's directory in `.ntc/plugins` instead.

---

## 2. Installing a plugin

### From a local directory

```bash
ntc plugin install ./hello-plugin
ntc plugin install C:/plugins/hello-plugin
```

The directory must contain `plugin.toml` at its root. `install` copies it into
`<config>/ntc/plugins/<id>/` (without any `plugin.state.toml`) and leaves it
untrusted.

### From a git URL

```bash
ntc plugin install https://github.com/example/ntc-hello
ntc plugin install git@github.com:example/ntc-hello.git
ntc plugin install file:///home/me/ntc-hello
```

`https://`, `http://`, `git@`, `ssh://`, `file://` and paths ending in `.git`
are cloned shallowly with `git clone --depth 1`. The manifest must be at the
repository root. `git` must be on `PATH`.

### Verifying the manifest hash

`--sha256` checks the manifest before anything is copied:

```bash
ntc plugin install https://github.com/example/ntc-hello \
  --sha256 9f2c...64-hex...
```

Compute the hash over the manifest text with CRLF normalized to LF, so a
Windows checkout and the committed git blob agree:

```bash
git show HEAD:plugin.toml | sha256sum
# or, for a local directory:
sed 's/\r$//' plugin.toml | sha256sum
```

A mismatch aborts the install and leaves the store untouched. The flag also
works in the form `--sha256=<hash>` and may appear before the source.

### Removing a plugin

```bash
ntc plugin remove com.example.hello
```

This deletes the user-store directory. The plugin's commands disappear on the
next `plugin …` invocation; no restart is needed.

---

## 3. Developing a plugin

### Directory layout

```text
my-plugin/
  plugin.toml        manifest (required)
  hello-plugin.exe   entry executable (name is up to you)
  ...                any other regular files/directories
```

Symlinks are refused at install time. `entry` must be a relative path inside
the plugin directory; absolute paths and `..` are rejected.

### Manifest

```toml
id = "com.example.hello"          # reverse-DNS, lowercase, immutable
name = "Hello"                    # display name
version = "0.1.0"
abi = 1                           # must match the host ABI
entry = "hello-plugin.exe"
description = "Example plugin"    # optional

[commands.greet]
summary = { en = "Greet someone", th = "ทักทาย" }
usage = "greet <name>"            # shown in help for both spellings
subcommands = ["now", "later"]    # optional static completion hints
flags = ["--loud", "-q"]          # optional static completion hints
export = true                     # default: expose `ntc greet`
completion = "auto"               # auto | none | dynamic
```

Rules:

- `id`: at least two dot-separated labels; lowercase ASCII letters, digits,
  `-` or `_`.
- `abi` must be `1`; a mismatched manifest is rejected.
- Every command has a non-empty `summary` map and a non-empty `usage`.
- Command names are bare words (no whitespace, not starting with `-`).
- `export = true` (default) exposes the command as a top-level name while the
  plugin is trusted and enabled; exported names must match
  `[a-z][a-z0-9_-]*`. Set `export = false` to keep a command namespaced only.
- An exported name cannot match a built-in, an existing alias or another
  enabled plugin's exported name. `plugin trust` refuses the collision and
  changes nothing.
- `subcommands` and `flags` are completion hints only; the host does not
  interpret or enforce them. There is no nested subcommand model.
- `completion = "auto"` appends generic filesystem candidates, `"none"`
  suppresses them, and `"dynamic"` adds live `command/complete` candidates and
  also suppresses files. Dynamic values are cached briefly and refreshed in
  the background, so completion never waits for the plugin.

`summary` is localized; missing locales fall back to `en`.

### Protocol

The host starts the entry executable once per command invocation. The child
receives **one** JSON-RPC 2.0 request line on stdin and must write **one**
response line to stdout, then exit.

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

`params.args` is the raw argument string after the command name, not an argv
array. `interactive` is whether the host's stdin is a terminal.

Response:

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "exit_code": 0,
    "stdout": "Hello, World\n",
    "effects": []
  }
}
```

- `exit_code` feeds the shell's pipeline status, so nonzero exits behave like
  a failing built-in in `&&` / `||` chains.
- `stdout` is printed by the host; ANSI is stripped when stdout is not a TTY.
- `effects` is optional and limited to:
  - `{ "chdir": "relative/or/absolute/path" }`
  - `{ "set_env": { "name": "NAME", "value": "value" } }`
  - `{ "unset_env": "NAME" }`

  Effects are applied after the response returns. Nothing else can mutate the
  shell's navigator, config or theme.
- stderr is inherited and is not parsed as protocol; it is the place for
  diagnostics.
- The response is capped at 4 MiB and the whole invocation times out at 60 s.
  One request/response per process; streaming is not supported yet.

### Dynamic completion

Commands with `completion = "dynamic"` may receive one extra request. It is
only sent for an enabled, exported direct command:

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "command/complete",
  "params": {
    "command": "greet",
    "line": "greet Al",
    "args": "Al",
    "cursor": 8,
    "cwd": "C:/work",
    "locale": "en"
  }
}
```

`line` is the text before the cursor, `cursor` is its byte length, and `args`
is the raw argument string after the command name. Reply with candidate
strings only:

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": { "candidates": ["Alice", "Alfred"] }
}
```

- Reply quickly: the host allows 200 ms and kills the child on timeout.
- stderr is discarded and `effects` are ignored for this method; completion is
  data, not a command result.
- The host never blocks the prompt on the request. It caches answers by plugin
  id, manifest hash, command, the line prefix before the active word, cwd and
  locale for 3 seconds; a miss shows the static hints and refreshes in the
  background.
- ANSI, newlines, control characters, candidates over 512 bytes and lists over
  100 entries are rejected or trimmed by the host.
- Protocol errors, timeouts or a stale trust state silently fall back to static
  hints.

A dependency-free Rust example lives in `plugins/ntc-dynamic`: build it with
`rustc --edition=2021 src/main.rs -o ntc-dynamic.exe`, then install and trust
`./plugins/ntc-dynamic`. It implements both `command/run` and
`command/complete`, and the repository's test suite compiles it and drives the
real background completion path.

### Minimal example (Python)

`plugin.toml`:

```toml
id = "com.example.hello"
name = "Hello"
version = "0.1.0"
abi = 1
entry = "hello.py"

[commands.greet]
summary = { en = "Greet someone" }
usage = "greet <name>"
```

`hello.py`:

```python
#!/usr/bin/env python3
import json
import sys

request = json.loads(sys.stdin.readline())
name = request["params"]["args"] or "World"
print(json.dumps({
    "jsonrpc": "2.0",
    "id": request["id"],
    "result": {
        "exit_code": 0,
        "stdout": f"Hello, {name}\n",
        "effects": [],
    },
}))
```

Make the entry executable (`chmod +x hello.py`). On Windows, prefer a native
executable or a launcher (`.exe`, `.bat`, `.cmd`) because shebang handling
depends on the system configuration.

### Test loop

```bash
ntc plugin install ./my-plugin
ntc plugin info com.example.hello      # check the parsed manifest and hash
ntc plugin trust com.example.hello     # prints the exported command names
ntc greet World                        # direct name
ntc plugin com.example.hello greet World   # namespaced form
ntc plugin untrust com.example.hello    # then edit and reinstall/trust
```

Re-run `plugin install` after changing the manifest or entry; install leaves
the plugin untrusted, so trust again. For project-local development, put the
directory in `<project>/.ntc/plugins/<id>/` and use `plugin trust` from that
project.

### Errors and debugging

- Invalid TOML, unknown manifest fields, a bad id, unsupported `abi`, empty
  required fields or an invalid `entry` are rejected with the manifest path.
- A JSON parse failure, missing result, timeout, oversized response or
  nonzero process exit is reported instead of being treated as success.
- Run the entry by hand with a sample request line to debug protocol issues:

  ```bash
  echo '{"jsonrpc":"2.0","id":1,"method":"command/run","params":{"command":"greet","args":"World","cwd":".","locale":"en","interactive":false,"caps":[]}}' | ./hello-plugin.exe
  ```

---

## 4. Security notes

- Plugins run as separate processes with **your OS permissions**; there is no
  sandbox or privilege drop.
- Installation copies regular files only; symlinks are refused.
- Loading requires an explicit `plugin trust <id>` and a matching manifest
  hash. Project plugins additionally keep their approval in the host config,
  so a repository cannot approve itself. Untrusted, modified or disabled
  plugins expose neither namespaced commands nor short top-level names.
- The declared effect list is the entire mutation surface available to a
  plugin. It can still do anything your user account can do outside the shell.
- Dynamic completion runs the same executable in the background. Its stdout is
  parsed as candidates only, stderr is discarded, effects are ignored and the
  request is killed after 200 ms.
- Review what you install, prefer `--sha256` for downloads, and untrust or
  remove plugins you no longer use.
