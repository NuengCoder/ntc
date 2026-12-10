<p align="center">
  <img src="https://img.shields.io/badge/version-2.5.1-blue.svg" alt="Version 2.5.1"/>
</p>

<h1 align="center">ntc 2.5.1</h1>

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

---

## What's new

- Every `serve` service now has its **own default port** and binds `127.0.0.1`
  (http-server 5080, files 5555, fake 6115, git 7124, igcare 9730, …); nothing is
  reachable on the LAN until you pass `--bind`.
- `serve files` prints an access line with the client IP for every upload,
  download, folder, rename and delete; `--quiet` / `--no-log` silence it.
- `serve mycom --all` (also `sys --all` / `top --all`) adds the GPU list and the
  current Wi-Fi network to the page, the text report and the JSON.
- `txtf` shows dotenv values as `NAME=******` unless ntc runs as root or
  administrator.
- `config env NAME=value` is now accepted as the same thing as
  `config env NAME value`.
- `ntpkg` installs **Docker Desktop** as `docker`; the previous standalone
  static CLI package is now `docker-cli`, and `postman` joins the package list.
- `serve <service> help` prints any service's flags and examples (the hinter
  suggests `help` after every service name too).
- The `git` hinter completes the flags of `branch`, `switch`, `log`, `reset`
  and `remote`, and `git log <flags>` now runs real git.
- `serve mycom` is a machine dashboard with a left sidebar (**Sys**, **Pid**,
  **This machine**, **User path**, **System path**, **Startup**, **Env**);
  `--allow-edit` unlocks startup edits, and PATH edits also need an elevated
  shell.
- `serve calmath` runs the shell's math engine in the browser and encodes,
  decodes or converts between formats.
- `serve igcare` edits the ignore/care lists of both stores in the browser
  (plus `.ntc.igcare` import and export); `--allow-edit` adds and removes
  entries on loopback.
- `serve deadlock` unlocks the encrypted vault in the browser: the master
  password stays in the tab and is re-sent with every request, and the
  listener is loopback only.
- `serve tutorial` reads the guided lessons in the browser — each step's goal,
  the line to type, its hint and one extra command — and prepares the sandbox
  the terminal `tutorial` uses; progress is kept in the tab.
- `serve tutorial --full` opens a real shell in the page (loopback only): the
  server keeps one `ntc` child per session, so `cd`, aliases and variables
  carry from step to step, and the tutorial itself marks a step done when the
  command meets its goal. Hint, skip and restart stay, and the terminal
  allowlist still applies.
- `serve network` is a Postman-style bench: a request builder (method, URL,
  params, headers, auth, body, timeout) with a response inspector and a `curl`
  copy, typed DNS lookups and port sweeps, web-path scans, ping and trace,
  downloads into a file and uploads from one, an SMTP test, and nmap / tshark /
  hashcat / sqlmap when they are installed. Everything that runs a local
  program or touches the filesystem needs a loopback bind.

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
  --bundle ntc-v2.5.1-linux-x86_64.tar.gz.bundle \
  --certificate-identity-regexp 'https://github.com/NuengCoder/ntc/.*' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  ntc-v2.5.1-linux-x86_64.tar.gz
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
