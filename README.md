<p align="center">
  <img src="https://img.shields.io/badge/version-2.5.2-blue.svg" alt="Version 2.5.2"/>
</p>

<h1 align="center">ntc 2.5.2</h1>

<p align="center">
  <b>Navigate · Toolkit · Center</b><br>
  Useful tools in your terminal, with NTC.
</p>

<p align="center">
  Windows · Linux · macOS · Android (Termux arm64)
</p>

<p align="center">
  <b>English</b> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.lo.md">ລາວ</a> ·
  <a href="README.zh.md">中文</a>
</p>

---

<p align="center">
  <img src="assets/ntc.gif" alt="ntc demo" width="700"/>
</p>

---

## What is ntc?

A multi CLI tool gathered in one CLI tool, with nice navigation commands.

| Command | What it does |
| ------- | ------------ |
| `tp` | Teleport savepoints |
| `ral` | Parameterized aliases |
| `ran` | Task runner |
| `nfe` | File explorer |
| `ne` | Built-in editor |
| `view` | Directory tree with sizes, filters and previews |
| `size` | File and folder sizes |
| `sys` | System monitor |
| `spec` | System specifications and disk usage |
| `gosc` | Continuous navigation |
| `fake` | Fake data generator |
| `serve files` | Serve your own drive through your device |
| `serve mycom` | Machine dashboard: CPU, memory, disks, processes, PATH, startup, env |
| `serve calmath` | Calculator: math, encode, decode and format conversion |
| `serve igcare` | Ignore/care list editor: global and project stores, import/export |
| `serve deadlock` | Encrypted password vault, unlocked with the master password |
| `serve tutorial` | Guided lessons in the browser; `--full` opens a real shell for the steps |
| `serve network` | Network bench: HTTP, DNS, port and web scans, ping/trace, transfer, mail, external tools |

…and more.

`help` for more info.

`tutorial` for testing the ntc sandbox.

---

## Shell shortcuts

| Shortcut | What it does |
| -------- | ------------ |
| `!!` | Repeat the previous command (`sudo !!`) |
| `{1..5}` | Numeric range: `1 2 3 4 5` |
| `{1..9..3}` | Numeric range with step: `1 4 7` |
| `{a..e}` / `{A-Z}` | Character range |
| `{png,jpg,ico}` | Alternatives; each becomes its own command |
| `Alt+.` | Insert the previous command's last argument |
| `cd -` | Jump back to the previous directory |

```bash
sudo !!                       # repeat the previous command with sudo
rmf *.{tmp,log}               # rmf *.tmp ; rmf *.log
mkd pdir/shiyan{1..3}         # create shiyan1, shiyan2 and shiyan3
cp report.{md,pdf} backup/    # two copy commands, one per file
```

`ntc` prints the rewritten line (`↳ …`) before running `!!` and before
destructive brace-expanded commands, so you can see what will happen. Run
`help expansion` for the full reference.

Brace groups also work in one-shot commands outside ntc's shell:
`ntc mkf file{1..10}` creates ten files. bash expands the group
before ntc starts; cmd passes it through and ntc expands it. Windows
PowerShell hands an unquoted group over as an encoded ScriptBlock, which ntc
restores, so the same command works there too. In PowerShell, quote forms it
cannot parse or would truncate: `ntc mkd 'pdir/{a,b}'` and any group followed
by more text, such as `ntc mkf 'file{1..10}.txt'`.

`$(…)` runs a command and puts its output back into the line, like bash:

```bash
cd $(where)                   # go to the directory holding ntc
say nice: $(spec | enhash sha256)   # nice: <hash of the spec table>
mkf "$(gs -l 1 pattern)"       # quote it when the output may contain spaces
```

The inner line is a full ntc command line — built-ins, run aliases, teleports
and system programs all work, and so do pipes. Several references on one line
expand left to right, nested ones work, single quotes keep `$(…)` literal, and
a command that fails leaves its reference as typed (so a ranfile `$(VAR)` on
the command line is never eaten).

---

## What's new

- `open <path>` opens a directory in **nfe**, ntc's own file explorer (the OS
  file manager when there is no terminal), and a web page, image, video,
  document, archive or program in the OS default program. Every other
  file — text, source or an unknown extension — opens in ntc's own editor, and
  `open -e` (`--edit`) forces the editor for any file. A bare `index.html`,
  `src/` or `"my notes.md"` works too; on Windows the installer adds ntc to
  Explorer's **Open with** list.
- `ran` targets take `os = ["windows"]` or `os = ["linux@arch"]`, so one
  `NTCRANFILE` can drive a release everywhere. A target for another platform is
  refused, a dependency that does not apply is skipped with its subtree, and
  `ran check` reports a misspelled platform or distro.
- `rmf *` asks twice: first to delete the listed matches, then "are you sure".
  A single named file still deletes without a prompt.
- `rnmf` and `rnmd` handle names with spaces: several `*` and `{mp3,mp4}`
  extension sets work in both operands, and `rnmf -s " " -rp "_" -e "{mp3,mp4}"`
  rewrites names in place.
- `ndb er` writes a self-contained `<db>.er.html` ER diagram next to the
  database (draggable cards, highlighted foreign keys), and `serve ndb` frames
  the same diagram in the browser without writing a file.
- Every `serve` service has its **own default port** and binds `127.0.0.1`
  (files 5555, http-server 5080, git 7124, igcare 9730, …); nothing is
  reachable on the LAN until you pass `--bind`.
- `serve files` logs every transfer and file operation with the client IP;
  `--quiet` / `--no-log` silence it.
- `serve <service> help` prints any service's flags and examples, and the
  hinter suggests `help` after every service name.
- `ntpkg` installs **Docker Desktop** as `docker` (the static CLI package is now
  `docker-cli`), and `postman` joins the package list.
- The `git` hinter completes the flags of `branch`, `switch`, `log`, `reset` and
  `remote`, and `git log <flags>` now runs real git.
- `serve` gained new services: `mycom` (machine dashboard), `network`
  (Postman-style bench), `tutorial --full` (a real shell in the page),
  `deadlock` (browser password vault), `igcare` (ignore/care editor) and
  `calmath` (calculator and format conversion).
- `ran add <target> -c "cmd"` creates a target and updates only the flags you
  pass (`-d`, `-os`, `-g`, `-b`, `-m "note"`); `ran edit <target>` does the
  same for a target that already exists, and both complete the target name and
  the flags. `-m` / `--comment` stores a free-text note that `ran list` and
  `ran info` print, and it travels through TOML, JSON and YAML. Comments in a
  TOML ranfile survive.
- `todo append <n> "text"` adds text to the end of task N; a trailing `!` or
  `!!` sets the task priority.
- `enhash` gains `crc` (CRC-32 as 8 hex digits) and `ck` (POSIX `cksum`), and
  `fake` gains the `hash_ck` type.
- Outside the ntc shell, `ntc tp` prints only the chosen path, and `ntc gos`
  / `ntc gosc` print it after their menu with no tree; so
  `cd "$(ntc tp work)"` works. `ntc pathcp` prints the path when the
  clipboard is not available.
- Config saves are safer: a failed write cannot truncate `config.toml`, a
  broken file is kept as `config.toml.corrupt-<stamp>`, and a broken
  `ntconfig.toml` is never replaced.
- `help --category` (`help -c`) groups the commands by area — network,
  navigation, files, run/aliases, paths/config, search, text and more —
  while plain `help` stays the compact list and `help --all` stays the full
  reference. Group headings are translated in all four languages.
- `txtf`, `txtc`, `view` and `viewf` take `--betw A[:B]` with the same forms
  as `betw` (one line, `f/s/h`, `l/g/e`, `m`, `fm/mf`, `ml/lm`, `10p`, …),
  and `txtc` also takes `--head` and `--tail`.
- `ui normal|modern` switches the UI characters: `ui normal` (the default)
  uses simple ASCII (`|--`, `+`, `=`, `|`, spinner `|/-\`), and
  `ui modern` uses the full box-drawing characters.

---

## Screenshots

<p align="center">
  <img src="assets/before_tp.png" alt="tp before" width="32%">
  <img src="assets/after_tp.png" alt="tp after" width="32%">
  <img src="assets/ral_info.png" alt="ral info" width="32%">
</p>

<p align="center">
  <img src="assets/after_ral.png" alt="ral after" width="32%">
  <img src="assets/ran_info.png" alt="ran info" width="32%">
  <img src="assets/after_ran.png" alt="ran after" width="32%">
</p>

<p align="center">
  <img src="assets/nfe.png" alt="nfe file explorer" width="32%">
  <img src="assets/ne.png" alt="ne editor" width="32%">
  <img src="assets/sys.png" alt="sys system monitor" width="32%">
</p>

<p align="center">
  <img src="assets/spec.png" alt="spec specs and disks" width="32%">
  <img src="assets/view_and_size.png" alt="view --size" width="32%">
  <img src="assets/view.png" alt="view directory tree" width="32%">
</p>

<p align="center">
  <img src="assets/serve.png" alt="serve services" width="32%">
  <img src="assets/serve_files.png" alt="serve files" width="32%">
  <img src="assets/serve_httpserver.png" alt="serve files HTTP server" width="32%">
</p>

<p align="center">
  <img src="assets/serve_chess.png" alt="serve chess" width="32%">
  <img src="assets/serve_git.png" alt="serve git" width="32%">
  <img src="assets/serve_arc.png" alt="serve arc" width="32%">
</p>

<p align="center">
  <img src="assets/serve_theme.png" alt="serve theme" width="32%">
  <img src="assets/serve_fake.png" alt="serve fake" width="32%">
  <img src="assets/serve_backup.png" alt="serve backup" width="32%">
</p>

---

## Install

### npm (all platforms)

```bash
npm install -g @nuengcoder/ntc
```

### pip (Windows x64 · Linux x64 · macOS x64 · macOS arm64)

```bash
pip install ntc-cli
```

Note: pip wheels are only published for the four platforms above.
Android/Termux arm64 and Windows ARM64 are not on PyPI — use npm or the
GitHub Release binaries for those.

### Other channels

- GitHub Releases — prebuilt binaries for every supported platform:
  https://github.com/NuengCoder/ntc/releases
- Windows installer — see the table below.
- Discord — questions, feedback and release news:
  https://discord.gg/gpUxpVuyV

---

## Platform support

| Platform | npm | pip | GitHub Release | Notes |
| -------- | :-: | :-: | :------------: | ----- |
| Windows 10/11 x64 | yes | yes | yes | `win_amd64` wheel |
| Windows 10/11 ARM64 | yes | no | yes | pip wheel not published yet |
| Windows 7 x64 | yes | no | yes | use installer / npm; signatures need SHA-2 updates KB4474419 + KB4490628 |
| Windows 7 ARM64 | yes | no | yes | installer / npm only |
| Linux x64 (glibc) | yes | yes | yes | `manylinux_2_28` wheel |
| Linux ARM64 (glibc) | yes | no | yes | pip wheel not published yet |
| macOS x64 | yes | yes | yes | `macosx_*_x86_64` |
| macOS ARM64 | yes | yes | yes | `macosx_*_arm64` |
| Android / Termux arm64 | yes | no | yes | Termux arm64 asset via npm fallback |

Legend: yes = supported · no = not available

---

## Verify a download

GitHub Release assets are covered by `SHA256SUMS` and a keyless sigstore signature (`.bundle`) from `.github/workflows/sign-release.yml`. This proves the files came from this repository's GitHub Actions workflow; it does not replace antivirus checks. Run that workflow for the tag after all hand-built assets are attached (it also runs when a release is published).

```bash
# 1. checksum
sha256sum -c SHA256SUMS        # macOS: shasum -a 256 -c SHA256SUMS

# 2. provenance
cosign verify-blob \
  --bundle ntc-v2.5.2-linux-x86_64.tar.gz.bundle \
  --certificate-identity-regexp 'https://github.com/NuengCoder/ntc/.*' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  ntc-v2.5.2-linux-x86_64.tar.gz
```

**macOS:** the Mach-O is unsigned because there is no free Apple Developer ID or notarization. npm and curl downloads do not set the quarantine attribute, so most users never see Gatekeeper. For a browser download, use **System Settings → Privacy & Security → Open Anyway** (macOS 15+ removed the right-click bypass).

**Windows:** executables are unsigned unless the release notes explicitly mention a SignPath Foundation signature. Check with `signtool verify /pa /v ntc.exe`. Authenticode removes the unknown-publisher prompt but does not stop antivirus heuristics; use the checksum and cosign when provenance matters.

---

## Use

```bash
ntc
```

---

<p align="center">
  <a href="README.th.md">ไทย</a> ·
  <a href="README.lo.md">ລາວ</a> ·
  <a href="README.zh.md">中文</a>
</p>

<p align="center">
  <a href="https://github.com/NuengCoder/ntc">GitHub</a> ·
  <a href="https://github.com/NuengCoder/ntc/releases">Releases</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="https://discord.gg/gpUxpVuyV">Discord</a>
</p>
