<p align="center">
  <img src="https://img.shields.io/badge/version-2.5.3-blue.svg" alt="Version 2.5.3"/>
</p>

<h1 align="center">ntc 2.5.3</h1>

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

**ntc** is a single-binary shell and toolkit for your whole workspace — *Navigate, Toolkit, Center*. It combines a smart shell with teleport savepoints, a file explorer and directory views, a built-in editor, parameterized aliases and a task runner, `.ntc` scripts, a package manager, system info and monitoring, and a family of local browser services (files, editor, spreadsheet, XO and chess, network bench, password vault and more). Windows, Linux, macOS and Termux, four languages, fully offline.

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
| `serve editor` | Web editor: explorer, tabs, Monaco, terminal, all editor modes |
| `serve xo` | Space-themed XO game: Simple / Complex / SComplex, bots, 2–4 player online rooms |
| `serve nsheet` | Spreadsheet web UI (Office-style dark theme): open CSV/TSV/JSON/XLSX/XLS, sort, filter, export; saving needs `--allow-write` |
| `serve ndoc` | Document editor web UI (Office-style dark theme): open/create DOCX/DOC/HTML/Markdown/TXT, format text, lists, tables and images; saving needs `--allow-write` |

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

- `clear` now works on Windows 7/8/8.1: the legacy console is wiped with the
  Win32 console API (fill the screen buffer with spaces and home the cursor,
  like `cls`) instead of VT escape sequences the old conhost cannot process.
  Windows 10/11 and other platforms keep the ANSI path unchanged.
- `serve editor` brings the editor TUI to the browser: `ntceditor` as a web UI
  with an explorer sidebar, Monaco tabs, an xterm.js terminal running the
  embedded ntc shell, and Normal/Insert/Visual/Query/Command modes, styled
  with the active ntc theme. It binds `127.0.0.1:48765` by default, refuses
  writes, terminal and command execution on a non-loopback bind, and accepts
  `--auth user:pass`. On Windows 7/8/8.1, where the TUI editor cannot open,
  `ne`/`nfe` point you to `serve editor` or `serve http-server`.
- `serve xo` adds a space-themed XO game service: Simple XO (3×3, 3 in a row),
  Complex XO (5×5 grid that grows on edge play, 5 in a row) and SComplex XO
  (planets with 3–5 color layers and seeded black holes; both planets and black holes are obstacles — no mark can be placed on them and they break lines). Local PvP, bots
  (Easy/Medium/Hard, Bot vs Bot), online rooms for 2–4 players with marks
  O/X/W/Z (simple 2P=3; complex/scomplex 2P=5, 3P=4, 4P=3), settings in
  `xo.db`, and `fill.wav` / `win.wav` / `lose.wav` sound cues.
- `serve nsheet` opens, creates and saves CSV/TSV/JSON/XLSX/XLS in a Word/Excel-style
  dark spreadsheet web UI with an Excel-style white grid (row 1 header, 1..20 and
  A..J pre-rendered, Home/Help tabs only; sort, search, add/delete rows and columns,
  export CSV/JSON/Markdown); it is read-only by default and `--allow-write` enables creating
  workbooks and in-place saving of all five formats (real XLSX/XLS output); the
  terminal `nsheet` refuses Windows 7/8/8.1 and points to `serve nsheet`.
- `serve nsheet --allow-write` adds Excel-style editing: range selection by
  click, Shift+click or drag with a clear range border and green fill handle;
  drag-fill for number, date, text+number and letter series (`a, b` →
  `c, d … x, y, z`); fill down/right (`Ctrl+D`/`Ctrl+R`); copy/cut/paste with
  formula reference adjustment; undo/redo; formulas with auto recalculation
  (`SUM`, `AVERAGE`, `COUNTIF`, `SUMIF`, `IF`, `IFERROR`, `ROUND`, text and
  math functions, `Σ Sum` and `ƒx Function…`); font size, bold/italic/underline,
  text/fill colors, alignment, Format as Table, gridlines toggle and selection
  stats (Sum/Avg/Min/Max/Count). XLSX saves formulas and cell styles; CSV, TSV
  and JSON save formulas that recalculate inside nsheet.
- `serve ndoc` opens, creates and saves DOCX, DOC (legacy Word binary/RTF), HTML, Markdown and TXT in a Word-style dark document editor web UI (default port 38536): font family, font size, bold/italic/underline/strikethrough, text color and highlight, alignment, paragraph styles, bullet/numbered lists with indent, tables (add/delete rows and columns, header toggle), embedded PNG/JPEG/GIF images with resize, alt text and alignment, undo/redo, page break and A4/Letter layout. It is read-only by default; `--allow-write` enables creating and in-place saving. DOCX and HTML keep rich formatting, while Markdown and TXT report dropped features. Legacy binary `.doc` files render like Word: stylesheet inheritance (fonts, fractional sizes, RGB colors, headings), paragraph spacing/indents, styled tables, PICF-sized images, TOC/HYPERLINK/PAGEREF fields, sections with headers/footers, page numbers and automatic pagination into separate sheets.
- New two-line prompt: `ntc [dir ~ (git)] [YYYY-MM-DD HH:MM]` then a configurable
  cursor symbol (`> ` default), with `config datetime ON|OFF` (default ON) and
  `config curzor_symbol <1-6>` (`1=>` `2=$` `3=%` `4=#` `5=:!` `6=@`).
  `mode highperformance` suppresses git and datetime at runtime without changing
  `config.toml`; `mode normal` clears the override.
- Config management: `config reset` / `config restore` replace `resetcg` /
  `restorecg`; `config backup [-f|--force]` writes `config.toml.bak` (or
  `config_N.toml.bak`); `config editor [key [value]|reset]` shows/edits
  `editor.toml`; `config open` and `config show` mirror `opencg` / `showcg`;
  `help config` lists all of them with the `config` prefix.
- Command updates: `ne --init|--super file.ntc` templates; `scr` runs `.sh`/`.zsh`
  via bash/zsh and `.cmd`/`.ps1` on Windows via cmd/PowerShell while refusing other
  non-`.ntc` files; `arc zip` / `arc unzip` aliases; `ignore show` / `care show`;
  `py_activate` → `py_venv` and `py_deactivate` → `py_devenv`; `wi -c <cmd>
  [-d <seconds>] [-l]` works like `watch` (runs the command every N seconds,
  default 2, logs to `wi.log` with `-l`, keeps the terminal scrollbar after quit)
  while plain `wi` keeps the file feed; the
  startup hint is three lines and explains `TAB` / `SHIFT+TAB` ghost-hint cycling.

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
  <img src="assets/serve_editor.png" alt="serve editor" width="32%">
  <img src="assets/serve_xo.png" alt="serve xo" width="32%">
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
  --bundle ntc-v2.5.3-linux-x86_64.tar.gz.bundle \
  --certificate-identity-regexp 'https://github.com/NuengCoder/ntc/.*' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  ntc-v2.5.3-linux-x86_64.tar.gz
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
