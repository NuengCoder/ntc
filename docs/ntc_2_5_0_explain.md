# ntc 2.5.1 — What It Is and Everything It Does

**ntc** (Navigate · Toolkit · Center) is one program that replaces a pile of small
utilities with a single consistent, colourful command line. It is a shell, a toolkit,
and a hub — hence the name.

- 118 built-in commands
- 4 languages (English, Thai, Lao, Chinese)
- Windows, Linux, macOS, Android/Termux
- One binary, no runtime dependencies

This document is the tour: what each area does and how to actually use it. For
line-level detail on any command, type `help <command>` inside ntc — that is always the
most current reference.

---

## Contents

1. [Install and first run](#1-install-and-first-run)
2. [The shell](#2-the-shell)
3. [Navigation](#3-navigation)
4. [Looking at files](#4-looking-at-files)
5. [Searching](#5-searching)
6. [Text processing](#6-text-processing)
7. [Files, archives, backups](#7-files-archives-backups)
8. [Networking](#8-networking)
9. [Security and encoding](#9-security-and-encoding)
10. [Media and data](#10-media-and-data)
11. [System information](#11-system-information)
12. [The editor](#12-the-editor)
13. [Serving things over HTTP](#13-serving-things-over-http)
14. [Automation: aliases, tasks, scripts](#14-automation-aliases-tasks-scripts)
15. [Packages, plugins, skills](#15-packages-plugins-skills)
16. [Configuration and themes](#16-configuration-and-themes)
17. [Recipes](#17-recipes)
18. [Getting help](#18-getting-help)

---

## 1. Install and first run

### Ways to install

| Platform | How |
|---|---|
| Linux / macOS | `curl -fsSL https://raw.githubusercontent.com/NuengCoder/ntc/main/install \| bash` |
| Any (npm) | `npm install -g @nuengcoder/ntc` |
| Any (Python) | `pip install ntc-cli` |
| Windows | the `.exe` installer from the releases page |
| Android / Termux | the `aarch64-linux-android` tarball, or the install script |

The shell installer checks your glibc (needs ≥ 2.35), requires `tar`, and needs
`libbz2` and `liblzma` for `.bz2` / `.xz` archives. It never uses `sudo` and never
edits your shell profile. If something is missing it tells you the exact package to
install for your distro.

Install somewhere specific:

```bash
NTC_INSTALL_DIR="$HOME/bin" bash install
```

### First run

```bash
ntc
```

You get a prompt. Try these three, in order:

```text
help                    # the compact command list
tutorial list           # ~40 guided lessons
tutorial navigation     # the first one, in a sandbox directory
```

The tutorial is the fastest way in: each lesson runs in a throwaway directory so you
cannot break anything.

### Two modes of operation

```bash
ntc                     # interactive shell
ntc view -d 2           # one command, then exit
ntc -c 'gs "TODO" | head 20'   # one exact command line, quoting preserved
ntc --here              # start in the current directory, ignoring the saved session
ntc -p ~/project        # start in a specific directory
ntc -n                  # open a new terminal window running ntc
```

`ntc <cmd>` and the interactive prompt run the *same* engine, so anything that works
in one works in the other. Use `-c` when your quoting is delicate — it passes the line
through untouched instead of reconstructing it from arguments.

---

## 2. The shell

### Pipelines and operators

ntc understands a familiar set, with one important rule: **an operator only counts
when it stands alone as a word.** So `age>30` is data, not a redirect.

```text
|        pipe
&&       run the next part only if this succeeded
||       run the next part only if this failed
;        run the next part regardless
>        write to a file (truncate)
>>       append to a file
<        read from a file
<<EOF    heredoc
<<<      here-string
```

Examples:

```bash
gs "TODO" | head 20
gs "panic" && say "found panics" || say "clean"
view -d 2 | count "src"
view -fs | sort -n | tail 10
```

### Heredocs

```bash
say <<EOF
line one
line two
EOF
```

### The filters

These commands read from a pipe as happily as from a file:

`head` `tail` `betw` `skip` `gs` `sort` `rev` `count` `trim` `line` `encode` `qel`
`qur` `clip`

```bash
tl file src/main.rs | sort -n | tail 5
```

### Shortcuts and expansions

| Shortcut | What it does |
|---|---|
| `!!` | Replace with the previous command (`sudo !!`) |
| `{1..5}` | Numeric range: `1 2 3 4 5` |
| `{1..9..3}` | Numeric range with step: `1 4 7` |
| `{a..e}` / `{A-Z}` | Character range |
| `{png,jpg,ico}` | Comma-separated alternatives |
| `Alt+.` | Insert the previous command's last argument |
| `$(cmd)` | Run a command and splice its output into the line |
| `cd -` | Toggle between the last two directories |

Each brace alternative becomes its own command, joined with ` ; `, so every
alternative is a command of its own:

```bash
rmf *.{tmp,log}               # rmf *.tmp ; rmf *.log
mkd pdir/shiyan{1..3}         # three mkdir commands
cp report.{md,pdf} backup/    # two cp commands
```

`$(…)` is command substitution, the way bash does it: the inner text runs as
its own ntc command line (built-ins, run aliases, `@teleport` paths, system
programs and pipes all work) and its output — trailing newlines dropped —
replaces the reference.

```bash
cd $(where)                          # the directory holding the ntc binary
say nice: $(spec | enhash sha256)     # nice: <hash of the spec table>
mkf "$(gs -l 1 pattern)"              # quote it when the output has spaces
```

Several references on one line expand left to right, nested ones work, single
quotes keep `$(…)` literal, and a command that fails leaves the reference
exactly as typed — so a ranfile `$(VAR)` on the command line is never eaten.
It also applies to one-shot `ntc <command>` runs.

`!!` always prints the rewritten line before it runs. Brace expansion prints a
preview only for destructive commands (`rmf`, `rmd`, `mv`, `cp`, `rm`, …), so
everyday `echo {1..3}` stays quiet. Run `help expansion` for the full reference.

Brace groups also work in one-shot commands outside ntc's shell:
`ntc mkf file{1..10}` creates ten files. bash expands the group before
ntc starts; cmd passes it through and ntc expands it. Windows PowerShell hands
an unquoted group over as an encoded ScriptBlock, which ntc restores, so the
same command works there too. In PowerShell, quote forms it cannot parse or
would truncate: `ntc mkd 'pdir/{a,b}'` and any group followed by more text,
such as `ntc mkf 'file{1..10}.txt'`.

### Ghost hints

As you type, ntc shows a dimmed completion of what it thinks you mean. `Tab` cycles
candidates, `→` or `End` accepts, `Esc` dismisses. It completes command names,
subcommands, flags, paths, teleport names, theme names and alias names.

If you pause on an empty prompt you also get a small teaching hint.

### Language

```bash
config lang thai        # or english / lao / chinese
```

Missing translations fall back to English rather than showing a blank.

---

## 3. Navigation

| Command | Alias | What it does |
|---|---|---|
| `cd <path>` | — | Change directory. Given a file, goes to its parent. |
| `cd to <name>` | — | Jump to a teleport. |
| `back [n]` | `b` | Go up *n* levels (default 1). |
| `godrive` | `god` | Switch drive (Windows) or mount (Linux). `godrive c` jumps straight to `C:`. |
| `gos` | — | Pick a subdirectory from a list and enter it. |
| `gosc` | — | Browse subdirectories continuously. `0` exits, `-N` goes up N. |
| `fgo` | — | Find a file, then jump to its parent directory. |
| `tp` | — | Teleports — named saved paths. |
| `tpb` | — | Teleport back to where you were. |

Outside the ntc shell, `ntc tp` prints only the chosen path; `ntc gos` and
`ntc gosc` print it after their menu and skip the tree. So
`cd "$(ntc tp work)"` works in bash, zsh, cmd and PowerShell.

### Teleports — the feature you will use most

A teleport is a named bookmark for a directory.

```bash
tp add work ~/projects/company        # save
tp add notes                          # save the current directory
tp                                    # interactive picker
tp jump work                          # go there
tp list                               # see them all
tp rnm work to job                    # rename
tp rm notes                           # delete
tpb                                   # undo the last jump
```

There is a shorthand: `@work` anywhere a path is accepted.

```bash
cd @work
cp build.zip @work/dist
view @notes
```

### Project files

```bash
init                    # set up NTCRANFILE.toml, ntconfig.toml, .opencode
init project myapp      # a fuller project skeleton
deinit                  # remove them again (asks first)
```

---

## 4. Looking at files

### Trees

```bash
view                    # the directory tree
view -d 3               # three levels deep
view -s                 # with sizes
view -t                 # with timestamps
view --sort size        # biggest first
view -ext rs toml       # only these extensions
view -cp                # copy the tree to the clipboard
view -f main.rs         # a single file, with line numbers
```

Focused variants:

```bash
viewd                   # directories only
viewf                   # files only, depth 1
views                   # flat, ls-like listing
views -s --sort size    # sorted by size
```

There is deliberately no `ls`. `views` is the `ls` equivalent: flat, one level,
colour-coded.

### Reading

```bash
txtf src/main.rs              # print with line numbers
txtf --head 40 src/main.rs    # first 40 lines
txtf --betw 10:20 file.txt    # lines 10 to 20
txtf --tail 20 file.txt
txtc src/main.rs              # copy the content to the clipboard
```

`txtf` also opens dotenv files (`.env`, `.env.local`, `prod.env`) even though they are
not source formats. When ntc is **not** running as root/administrator, every value is
replaced with `NAME=******` — keys, comments and blank lines stay readable — so a demo
or a screen share cannot leak a token. Run it from an elevated shell when you genuinely
need to read the values.

`betw` accepts symbolic endpoints — `f`/`s`/`h` for first/start/head, `l`/`g`/`e` for
last, `m` for middle, `fm`/`ml` for quarters, `Np` for a percentage:

```bash
betw f:20 file.txt
betw 50p: file.txt      # from the 50% mark to the end
```

### Sizes

```bash
size                    # this directory
size -p ~/Downloads     # another one
size -t                 # include timestamps
```

---

## 5. Searching

Five related commands, one shape:

| Command | Searches | Then |
|---|---|---|
| `fs <pattern>` | file names | lists them |
| `ds <pattern>` | directory names | lists them |
| `locate <pattern>` | both | lists them |
| `fsc <pattern>` | file names | lets you pick one and shows/copies it |
| `fgo <pattern>` | file names | jumps to the chosen file's directory |
| `gs <pattern>` | file *contents* | lists file:line hits |

All take `-d <n>` for depth and `--no-fuzzy` to force exact matching.

```bash
fs config -d 3
locate test
fgo main.rs
```

### Content search

```bash
gs "fn main"
gs "TODO" -p '*.rs'           # only Rust files
gs "error" -A 3 -B 1          # with context lines
gs "panic" -x                 # literal, not regex
gs "fn|struct"                # OR with |
gs "unsafe" -I                # interactive, 10 hits per page
gs "old_name" -l 5            # limit
gs "main" -h                  # starts with
gs "test" -g                  # ends with
gs "exact line" -w            # whole line
gs "Exact" -z                 # case sensitive
```

`gs` also reads from a pipe:

```bash
view -fs | gs "test"
```

### Search and replace

```bash
qur '*.rs' -s "old_name" -rp "new_name"     # preview
qur '*.rs' -s "old_name" -rp "new_name" -dp # do it
```

---

## 6. Text processing

### Line slicing

```bash
head 20 file.txt        # first 20
tail 20 file.txt        # last 20
skip 10 file.txt        # drop the first 10
skip -x 2,5,8 file.txt  # drop specific lines
betw 10:20 file.txt     # a range
```

### Transforming

```bash
sort file.txt               # alphabetical
sort -n file.txt            # numeric
sort -r file.txt            # reverse
sort -u file.txt            # unique
sort -f file.txt            # ignore case
rev file.txt                # reverse each line
rev -u file.txt             # reverse the line order instead
line file.txt               # number the lines
trim "  " file.txt          # strip a pattern
count "error" file.txt      # count occurrences
count -l                    # count piped lines
```

### Formatted output

`nprintf` is a bash-style printf with no trailing newline:

```bash
nprintf "%-20s %5d\n" name 42
nprintf "%.2f%%\n" 99.5
```

Supports `%s %d %i %u %o %x %X %c %b %q %f %e %g %a %%`, width and precision
(`%-8s`, `%05d`, `%.2f`, `%*s`), and the escapes `\n \t \r \\ \" \xHH \0NNN \c`.

### qel — a real awk

`qel` is not a flag on something else; it is a complete record/field processor with
`BEGIN`/`END`, patterns, ranges, `$0..$NF`, `NR`/`FNR`/`NF`/`FILENAME`, arrays,
`if`/`while`/`for`/`for-in`, and user functions.

```bash
qel '{ print $1, $3 }' data.txt
qel -F , '{ sum += $2 } END { print sum }' sales.csv
qel --csv --header '{ print $name }' people.csv
qel '/error/ { print NR": "$0 }' app.log
qel --json 'BEGIN { print "start" } { print $0 }' data.json
```

Input modes: `--csv --tsv --json --json-lines --header --awk`.

### Conversions

```bash
fmt json config.json to yaml
fmt toml Cargo.toml to json -o cargo.json
fmt yaml ci.yml to toml
```

---

## 7. Files, archives, backups

### Creating and deleting

```bash
mkf a.txt b.txt c.txt       # comma lists work
mkd src utils tests
rmf old.txt
rmd olddir
rnmf old.txt new.txt
rnmd olddir newdir
rnmf "* *.{mp3,mp4}" "*_*.{mp3,mp4}"   # several '*' and {a,b} extension sets
rnmf -s " " -rp "_" -e "{mp3,mp4}"     # replace every space in matching names
rnmd -s " " -rp "_"                    # same for folder names
```

Wildcards expand **after** a confirmation, so nothing surprising happens. Names
with spaces can be quoted, matched with more than one `*`, or rewritten with
`-s <text> -rp <replacement>` and an optional `-e|--ext <ext,...>` filter; the
substitution only edits the name, so a file never loses its extension.

### Copying and moving

```bash
cp src dst
cp @work/dist ./build        # teleport source
mv old.txt new.txt           # also `move`
cp '*.log' archive/ -f
```

### Archives

```bash
arc create backup.zip src docs
arc create backup.tar.gz src
arc list backup.zip
arc extract backup.zip out/
```

### Backups

Project snapshots, with diff and undo:

```bash
backup create                # snapshot now
backup list                  # what you have
backup restore               # restore the latest (asks)
backup restore --deleted     # include deleted files
backup diff                  # what changed since the last snapshot
backup undo                  # undo the last restore
backup clear --force
```

Backups live in `~/.ntc/backups/<project-hash>/`, so they follow the project, not the
directory you happen to be in.

### Reports

```bash
report project md --name REPORT
report project html --name REPORT
report project pdf --name REPORT
report project docx --name REPORT
report project xlsx --name REPORT
report project json --name REPORT
```

Also `txt`. This is how you turn a directory into a document.

---

## 8. Networking

### HTTP

```bash
http https://api.github.com/repos/NuengCoder/ntc
http POST https://api.example.com/items --json '{"name":"x"}'
http GET https://api.example.com -H "Authorization: Bearer TOKEN"
http GET https://api.example.com -q page=2 -q limit=50
http GET https://api.example.com -a user:pass
http GET https://example.com -o page.html
```

Methods: GET, POST, PUT, PATCH, DELETE, HEAD, QUERY.

### Download and upload

```bash
dl https://example.com/big.iso
dl https://example.com/big.iso --resume
dl --history
up file.zip https://example.com/upload
up file.zip https://example.com/upload --put --auth user:pass
```

### Diagnostics

```bash
ping example.com
ping example.com -c 10
trace example.com            # also `tracert` / `traceroute`
dns example.com
dns example.com -t MX
ipcfg
```

### Ports and processes

```bash
scan port 192.168.1.1
scan port 192.168.1.1 --top 100
scan pid --sort memory
scan pid --min-memory 500
```

### `scan waep` — web path enumeration

```bash
scan waep https://target.com -w wordlist.txt
scan waep https://target.com -x php,html -m HEAD -s 200,301
scan waep https://target.com -r -d 2 -c 20
```

### SSH

```bash
nssh add prod --host 10.0.0.5 --user deploy --key ~/.ssh/id_ed25519
nssh add lab --host 10.0.0.9 --user root --pass-env lab_pass
nssh                        # pick a profile
nssh ssh prod --cmd "uptime"
nssh cp ./build.tar.gz prod:/tmp/
nssh ls
nssh keygen
```

`--pass-env` names a secret stored in the `deadlock` vault, so no password is ever in
a config file.

### Email

```bash
smtp -i                                 # create a profile interactively
smtp --id-ls
smtp -t someone@example.com -s "Subject" -b "Body"
smtp -t a@b.c -f report.pdf -s "Report" -b "See attached"
```

---

## 9. Security and encoding

### The vault

`deadlock` is an encrypted password vault with its own sub-shell. AES-256-GCM under an
Argon2id-derived key, protected against deletion at the OS level, and mirrored into the
OS credential store so other commands can resolve `pass-env` names without opening it.

```text
ntc> deadlock
vault> master-pass            # set the master password
vault> add prod_db Hunter2!
vault> ls
vault> rmpw prod_db
vault> exit
```

Then:

```bash
smtp --deadlock -t a@b.c -s "hi" -b "body"
nssh add box --host 1.2.3.4 --user root --pass-env prod_db
```

### Encoding

Eight codecs, both directions, plus a converter:

```bash
encode b64 "hello"
encode hex "hello"
decode b64 aGVsbG8=
cvcode b64 aGVsbG8= to hex
encode url "a b&c"
```

Codecs: `hex`, `b64`, `b2`, `b10`, `url`, `utf8`, `utf16`, `ascii`.

### QR codes

```bash
qr "https://example.com"            # draw it in the terminal
qr encode "text" -o code.png
qr decode code.png
```

---

## 10. Media and data

### Images

```bash
image photo.png            # inline in the terminal
image photo.png --sixel    # force sixel
image add *.png            # copy images into the current directory
image                      # picker
```

### Media scanning

```bash
nms scan
nms scan -d 3
nms scan -l 3mn            # only tracks longer than 3 minutes
nms scan -s                # with sizes
```

> `nms` is a **scanner**, not a player. Playback was removed in 2.5.1 because it
> required an OS audio backend that Windows 7 does not provide.

### SQLite

```text
ntc> ndb
ndb> interface data.db
ndb> tables
ndb> schema users
ndb> sql "SELECT * FROM users LIMIT 5"
ndb> write YES "UPDATE users SET active = 1"
ndb> exit
```

Read-only until you type `write YES`, deliberately.

### Spreadsheets

```bash
nsheet open data.csv                       # full-screen TUI
nsheet view data.csv --filter age>30 --sort name
nsheet view data.csv --export json -o out.json
nsheet view data.csv --export md
```

### Fake data

```bash
fake gen name,email,phone -n 100
fake gen user -n 50 -f csv -o users.csv
fake gen user -n 50 -f xlsx -o users.xlsx
fake gen address -n 20 -f sql
fake gen -g mygroup
fake types
fake locales
```

---

## 11. System information

```bash
sys                        # live monitor; also `top`
sys -d 2                   # refresh every 2 seconds
sys --json
sys --all                  # + GPU utilization and Wi-Fi signal/rx/tx
spec                       # CPU, GPU, RAM, storage, OS, serial
uptimi                     # uptime, time, load average
showenv                    # environment and PATH
where                      # ntc's own paths
where cargo                # find a binary
doctor                     # is anything misconfigured?
```

### PATH management

```bash
usrpath show
usrpath add --cwd
usrpath add /opt/tool/bin
usrpath rm 3
usrpath move 1 3

syspath show               # same verbs, system scope
```

### Timing

```bash
time cargo build
time --bench 5 cargo build
time --compare "cargo build --release"
time --count 5mn           # countdown
```

### Weather and temperature

```bash
tmprt weather
tmprt weather Bangkok
tmprt city Bangkok
tmprt key YOUR_OPENWEATHER_KEY
tmprt com                  # live hardware temperatures
```

### Windows startup programs

```bash
autoup list                # Windows only
autoup add syncthing "C:\Tools\syncthing.exe"
autoup disable syncthing
```

---

## 12. The editor

```bash
ne                      # welcome screen
ne src/main.rs
ne src/main.rs:120      # open at line 120
ne --init script.ntc    # new file from a template
ne --super main.mq5     # new file from the "super" template
```

The welcome buffer is labelled `[welcome]`, lives in ntc's config directory
(`<config>/ntc/welcome.ntcEditor`) rather than the current folder, and is rewritten on
every `ne` when the shipped text changed — so `ne` in any project never creates files
beside your code, and an old copy is refreshed instead of lingering.

The full keymap is in the welcome screen and behind `?`. The essentials:

### Modes

| Mode | Enter | Leave |
|---|---|---|
| Normal | home | — |
| Insert | `i` | `Esc` or `Ctrl+Q` |
| Visual | `v` | `Esc` |
| Query | `q` | `Esc` |
| Command | `:` or `;` | `Esc` |
| Gmode | `g` | `Esc` |

### Normal mode

```text
i / v / q      Insert / Visual / Query
x / c          Save / copy (selection, else the line)
e / b          File explorer / fuzzy file finder
f / t / u      Search / terminal panel / encoding picker
n / m          New file / new directory
g / Ctrl+J     Gmode / jump to line
? / 0          Help / quit
h j k l        move (also a=left s=down w=up d=right)
Shift+dir      extend selection
Ctrl+h / Ctrl+l  previous / next word
```

### Insert mode

```text
Ctrl+S         save              Ctrl+Z / Ctrl+R  undo / redo
Ctrl+A/C/X/V   select all / copy / cut / paste
Ctrl+D         cursor at next occurrence
Ctrl+K/L/M     kill line / select line / split line
Ctrl+F / Ctrl+B  search / file finder
Ctrl+N         toggle completion, signature help, hover
Ctrl+T         terminal panel    Ctrl+E  file explorer
```

### Commands

```text
:w  :wq  :q  :q!     save, save+quit, quit
:e!                  reload from disk
:ne <file>           open an existing file
:touch <f>  :mkf <f> create a file and open it
:mkdir <d>           create a directory
:cd <path>  :back [N]
:theme <name>        switch theme
:git diff  (:gd)     diff the file
:git blame (:blame)  blame the current line
:run                 run this file via nerun.toml
:! <cmd>             run a shell command
```

### Things worth knowing

- **Auto-save is on by default.** `:auto off` stops it.
- **Tabs** — up to 32. `g` then `t` / `T` / `qt` / `aqt`.
- **Mouse works** — click to place the cursor, drag to select, wheel to scroll, click a
  tab to switch.
- **External edits reload automatically** while the buffer is clean.
- **Session restore** brings back your tabs, cursor and scroll next time.
- **Crash recovery** — after a crash you are offered the last snapshot.
- **Language service** for `.mq4`/`.mq5`/`.mqh` and `.ntc`: completion, signature help
  with the active parameter highlighted, and hover.

### The file explorer

```bash
explorer                # or `nfe`
```

`h` help · `b` parent · `f` find · `/` filter · `n` new file · `m` new dir · `r`
rename · `d` delete · `i` hidden files · `s` sort · `F5` refresh · `e` open in the
editor.

---

## 13. Serving things over HTTP

`serve` is an embedded HTTP server with 19 services.

```bash
serve files                          # browse and upload files
serve http-server                    # plain static directory
serve git                            # browse a repository
serve chess                          # play chess
serve chess --online                 # with a lobby
serve ndb data.db                    # browse a SQLite database
serve theme                          # preview themes
serve arc                            # browse archives
serve backup                         # browse backups
serve fake                           # fake data API
serve config                         # view config
serve mdview                         # read Markdown
serve ral                            # edit run aliases, preview expansions
serve ran                            # inspect NTCRANFILE targets and dry-run plans
serve ran --allow-run                # also run targets from the dashboard
serve mycom                          # machine dashboard (Sys, Pid, This machine, …)
serve mycom --all                    # + GPU utilization and Wi-Fi signal/rx/tx
serve network                        # request builder, DNS, port/web scan, tools
serve calmath                        # calculator
serve igcare                         # care log
serve deadlock                       # encrypted vault
serve tutorial                       # guided tutorial
serve ran help                       # full flags and examples for any service
```

`serve <service> help` (same as `--help` / `-h`) prints that service's usage,
every flag and its examples; a bare `serve` only lists the services. The hinter
completes `help` after every service name.

Like every service, `serve ral` and `serve ran` bind to loopback by default. `serve ral` lists both
alias stores, parses `#param --hint-*` annotations, previews an expansion, and
can create, update, rename, delete, import and export aliases. Export is in the
header for either scope, and the hint box completes command parameters
(`#name`), `--hint-*`/`--select-*` flags and named hint lists while you type.
Writes run through the same name and hint validation as `ral add`/`ral edit`
and apply immediately to the shell. On a non-loopback `--bind` the page stays
read-only.

`serve ran` shows validation problems, target dependencies, expanded commands
and a dry-run plan. With `--allow-run` (loopback only) it can execute a target:
one run at a time, output polled into the page, a Cancel button that kills the
target's whole process tree, and a short in-memory history. Running targets show
a rotating spinner. The log keeps ANSI true color, follows new output, and
collapses `\r` progress frames onto one line; Cancel disables as soon as the
request is sent. Without the flag every run request is refused. Both pages list
each alias/target as its own bordered row and theme their scrollbars.

Each `serve` page uses its own accent palette and base font size (`ral` violet,
`ran` teal, `config` blue, `git` green, `arc` orange, `mdview` pink, `ndb` sky,
`backup` gold, `fake` magenta) so the dashboards stay distinguishable.

Common flags:

```bash
serve files --port 3000
serve files --bind 127.0.0.1
serve files --auth user:pass
serve files --share                  # print the LAN URL
serve files --qr                     # print a QR code for it
serve files --tunnel                 # expose it through cloudflared
serve files --spa                    # single-page-app fallback
```

> **Safety defaults:** every service binds to loopback (`127.0.0.1`) until you pass
> `--bind`. Each service also has its **own default port**, so two dashboards — or two
> shells — run side by side without a bind conflict:

| Service | Default |
|---|---|
| `http-server` | `127.0.0.1:5080` |
| `files` | `127.0.0.1:5555` |
| `fake` | `127.0.0.1:6115` |
| `git` | `127.0.0.1:7124` |
| `igcare` | `127.0.0.1:9730` |
| `arc` | `127.0.0.1:10103` |
| `tutorial` | `127.0.0.1:12345` |
| `backup` | `127.0.0.1:21315` |
| `mdview` | `127.0.0.1:24149` |
| `theme` | `127.0.0.1:24855` |
| `mycom` | `127.0.0.1:27342` |
| `ral` | `127.0.0.1:30132` |
| `ran` | `127.0.0.1:30134` |
| `calmath` | `127.0.0.1:31239` |
| `config` | `127.0.0.1:34366` |
| `chess` | `127.0.0.1:38533` |
| `ndb` | `127.0.0.1:44200` |
| `deadlock` | `127.0.0.1:44444` |
| `network` | `127.0.0.1:45559` |

> Any of these can be overridden per run (`--port`, `--bind`) or permanently in
> `serve config` / `config serve <service>`. `ndb` is read-only until you pass
> `--write`.

`serve files` logs every transfer and file operation as one access line, prefixed with
the client IP — `IP - UPLOAD name (size)`, `IP - DOWNLOAD name (size)`, `IP - MKDIR
name`, `IP - RENAME old -> new`, `IP - DELETE name`. `--quiet` / `--no-log` turns those
lines off, which is what you want when the terminal is also a demo screen.

`serve git` logs `IP - METHOD /api/...` for API traffic, and its **Remotes** tab can add
and remove remotes from the browser (`POST /api/remote/add`, `/api/remote/remove`)
instead of dropping back to the CLI.

`serve network` expands ntc `$env` variables inside the tools argument form, so a saved
command can carry `-H "$TOKEN"` without writing the secret into the page.

`serve mycom` and `sys`/`top` share an optional `--all` switch that adds the hardware
extras — every detected GPU adapter with its own utilization bar (the dashboard's
**Sys** page draws one card per GPU, like the CPU threads, and refreshes the
percentages with each poll), and the current Wi-Fi network (SSID, state, signal,
received/sent kbps sampled over a quarter second) — to the page, the text report and
the JSON output. On Windows the percentages come from the WDDM `GPU Engine`
performance counters Task Manager reads, so AMD and Intel adapters report next to
NVIDIA ones; `nvidia-smi` is the fallback, and Linux reads the `amdgpu` sysfs
counter. Adapters with no counter at all (virtual displays) show `-` in the
percentage slot.

`--tunnel` needs `cloudflared` installed (`ntpkg install cloudflare`, or `pkg install
cloudflared` on Termux). `--share` and `--qr` only advertise; they do not change auth.

---

## 14. Automation: aliases, tasks, scripts

### Aliases (`ral`)

```bash
ral add ll "view -d 1"
ral add gs2 "gs ${1} | head ${2:-20}"
ral add deploy "ran build && nssh ssh prod --cmd 'systemctl restart app'"
ral list
ral info deploy
ral rm ll
```

Aliases are real templates: `${1}` positional, `${2:-20}` with a default, `$*{rest}`
for the remaining words.

```bash
gs2 TODO          # → gs TODO | head 20
gs2 TODO 5        # → gs TODO | head 5
```

Aliases can expand *into* pipelines, and they work in `ntc <cmd>` too.

### Tasks (`ran`)

`NTCRANFILE.toml` holds named tasks:

```bash
ran                    # run the `standalone` target
ran build              # run a named target
ran list
ran info build
ran check              # validate the file
ran --dry-run build
ran fmt toml           # convert the file format
ran add build -c "cargo build" -d lint   # create or update one target
ran edit build -c "cargo build --release" # change only the fields you pass
```

Outside the ntc shell, prefix the command: `ntc ran build`. Inside the shell, the
short form is enough. `ran help` prints the portable `ntc ran ...` usage lines,
and adds a note about the short form only when you are already in the ntc shell.

`ran fmt` cannot preserve free-form comments, but every converted file keeps a
usage header at the top: comments in TOML/YAML, and a `usage` array in JSON
(JSON has no comments). The header uses `ntc ran ...` so the file remains
self-explanatory when opened from a normal shell. `ran init` uses the same
`ntc ran ...` usage block.

A target can carry two optional hooks:

```toml
[targets.build]
deps = ["lint"]
cmd = "cargo build --release"
good = "echo build ok"       # runs after `ran build` succeeds
bad = "echo build failed"    # runs after it fails, aborts or is cancelled
```

Hooks belong to the target you actually run: `ran build` runs `build`'s
`good`/`bad`, but the `lint` dependency never runs its own hooks unless `ran
lint` is typed. `ran list`, `ran info`, `ran --dry-run`, `ran check` and
`serve ran` all understand the fields.

A target can also name the platforms it belongs to:

```toml
[targets.win32]
os = ["windows"]
cmd = "build.cmd"
```

`os` accepts `windows`, `linux`, `mac`, `android`, `termux` and `wsl`; omit it, or use
`any`, for every platform. One distribution narrows it further:

```toml
[targets.appimg]
os = ["linux@arch"]
cmd = "appimagetool dist/AppDir"
```

`linux@<distro>` takes the `ID` or `ID_LIKE` value from `os-release`, so
`linux@debian` also matches Ubuntu and Mint. A target for another platform is
refused with the reason, and a dependency that does not apply is skipped with its
own subtree — so one ranfile can drive a release on every OS. `ran list` shows the
targets that can run here and names the rest, dimmed, and `ran check` reports a
misspelled platform or distro.

### Scripts (`.ntc`)

A script is a file of ordinary command lines:

```bash
scr deploy.ntc
scr deploy.ntc production 2      # $1 and $2
scr -c broken.ntc                # keep going after errors
scr init build                   # create a starter script
scr ls
scr check deploy.ntc
```

You can also run a script by typing its name at the prompt.

### Math

```bash
math "sin(PI/2)"
math "2^10"
math timer 30
math fun add double "2 * ${1}"
math double 21
```

### Todo

```bash
todo add "write the docs"
todo add "ship 2.5.1" -> 1     # insert at position 1
todo append 1 "with more detail"  # add text to task 1
todo done 2
todo move 3 1
todo info
todo clear
```

### Hashes and checksums

```bash
enhash sha256 file.txt
gs error | enhash crc
enhash ck "123456789"       # 930766865 9
```

`crc` prints CRC-32/IEEE as 8 hex digits; `ck` prints the POSIX `cksum`
value and the byte count.

### Clipboard history

```bash
clip                    # list
clip select 3
clip clear
```

### Git shortcuts

```bash
git status             # also `git st`
git branch -a          # also `git b`
git log                # also `git l`
git log --oneline --graph   # flags go to real git
git switch -c feature
git reset --hard HEAD~1
git remote -v
git diff
git <anything else>    # passes through to real git
```

The hinter completes the real flags of `branch`, `switch`, `log`, `reset` and
`remote` (which also suggests its `add`/`set-url`/`prune`/… subcommands). A bare
`git log` keeps the short ntc list; adding any flag hands the call to real git.

### Quick Command (QSC)

A global hotkey that captures a line into ntc:

```bash
config qsc "#c 0"      # set the hotkey (Ctrl+0 here)
qsc listen
qsc status
qsc startup on
```

---

## 15. Packages, plugins, skills

### Language runtimes

```bash
ntpkg install node
ntpkg install python 3.12
ntpkg list
ntpkg use python 3.11
ntpkg which node
ntpkg search rust
ntpkg available
ntpx node npm init -y          # run a binary from an installed package
ntpkg install docker           # Docker Desktop: real engine + GUI
ntpkg install docker-cli       # standalone docker/dockerd binaries (mini Docker)
ntpkg install postman          # Postman Desktop API client
```

`docker` follows Docker's own per-platform releases (Windows installer with an
elevated quiet install, macOS `Docker.dmg` copied to `/Applications`, Linux
`.deb`), resolves the current version from Docker's appcast, and records the
resulting CLI directory. `docker-cli` is the previous static-binary package and
keeps the distro engine names in `devops-tool` and the package-manager hints.
`postman` installs the evergreen desktop build: a silent per-user installer on
Windows, a self-contained app on macOS/Linux. On Linux and macOS `ntpkg install`
still recommends the system package manager unless you add `--force`; on Termux
`docker` and `postman` have no Android build.

### Python virtual environments

```bash
py_activate                # auto-detect .venv / venv in the current directory
py_activate ~/envs/data
py_deactivate
```

### Plugins

Plugins are separate executables speaking JSON-RPC over stdio. They are **untrusted
until you say otherwise**, and the manifest hash is pinned when you trust one.

```bash
plugin install ./my-plugin
plugin install https://github.com/user/ntc-plugin
plugin list
plugin info com.example.hello
plugin trust com.example.hello
plugin enable com.example.hello
plugin run com.example.hello greet world
plugin com.example.hello greet world    # shorthand
plugin untrust com.example.hello
plugin remove com.example.hello
```

A plugin cannot shadow a built-in command, and a project cannot grant itself trust —
approval is recorded in *your* config, keyed by the project path.

### AI skills

```bash
skill                                  # list
skill avail
skill add my-skill to opencode
skill download owner/repo/skill-name
skill info opencode
```

---

## 16. Configuration and themes

### Settings

```bash
config                          # show everything
config output                   # read one key
config depth 4                  # write one key
config threads 8
config lang chinese
config autosuggest off
config watch on
config env FOO bar -g
```

Useful keys: `output`, `depth`, `linenumbers`, `color`, `threads`, `history`,
`autosuggest`, `idle`, `git`, `dir_view`, `file_view`, `info`, `auto_clear_screen`
(`acs`), `intro_view`, `todo format`, `lang`, `serve`, `update_check`,
`integration_shell`, `code_tools`.

### Per-directory config

`ntconfig.toml` holds settings that only apply in one project — ignore lists, aliases,
env vars, fake groups.

```bash
local init              # create it
local                   # show it
local deinit            # remove it
```

Inside a directory that has one, writes go to the local file by default. Add `-g` to
target the global config instead. **A local command can never modify the global config
by accident.**

### Config files

```bash
showcg                  # a readable overview
opencg                  # open config.toml in the editor
resetcg                 # reset to defaults (offers a backup first)
restorecg               # restore from that backup
```

### Ignoring things

```bash
ignore dir node_modules target .venv
ignore ext log tmp
ignore file .DS_Store
care dir vendor          # un-ignore
igcared                  # show all rules
igcare export --all 1
igcare import rules.ntc.igcare
```

`care` always wins over `ignore`, and a *local* `care` wins over a *global* `ignore`.

### Themes

```bash
theme                   # picker
theme list
theme use dracula
theme current
theme add mine
theme edit mine
theme make mine
theme export mine
theme import theme.ntc_theme
theme where
```

Themes live in `<config>/ntc/themes/*.ntc_theme`.

---

## 17. Recipes

**Find the biggest files in a project**

```bash
view -fs --sort size | head 15
```

**Count lines of Rust**

```bash
tl ext rs
```

**Find every TODO and count them**

```bash
gs "TODO" | count -l
```

**Snapshot before a risky change**

```bash
backup create && ran test
```

**Serve a folder to your phone**

```bash
serve files --share --qr
```

**Rename a pattern across files**

```bash
qur '*.md' -s "old_name" -rp "new_name" -dp
```

**Turn a directory into a PDF report**

```bash
report project pdf --name INVENTORY
```

**Check a server and jump in**

```bash
ping 10.0.0.5 -c 3 && nssh ssh prod
```

**Sum a CSV column**

```bash
qel -F , '{ s += $3 } END { print s }' sales.csv
```

**Bulk-rename with a pattern**

```bash
rnmf 'IMG_*.jpg' 'photo_*.jpg'
```

**Preview a file without leaving the prompt**

```bash
txtf --betw 1:40 src/main.rs
```

---

## 18. Getting help

```text
help                    # compact list of every command
help --all              # full reference
help <command>          # detail on one command
help pipe               # the operator and filter reference
<command> -h            # same as help <command>
tutorial list           # guided lessons
```

`help` is generated from the same table the shell dispatches from, so it cannot drift
out of date the way a hand-written document can.

If a command is misbehaving, `doctor` checks config, PATH, the ranfile and `ntpkg` and
tells you what looks wrong.

---

## Appendix — the full command list

| Command | Aliases | What it does |
|---|---|---|
| `arc` | — | Create, list and extract archives |
| `autoup` | — | Manage Windows startup programs |
| `back` | `b` | Go up to the parent directory |
| `backup` | — | Project snapshots: create, list, diff, restore, undo |
| `betw` | — | Print lines A to B |
| `care` | — | Un-ignore a directory, extension or file |
| `cd` | — | Change directory |
| `clear` | — | Clear the screen |
| `clip` | — | Clipboard history |
| `config` | `cfg` | Show or change any setting |
| `count` | — | Count occurrences |
| `cp` | — | Copy a file or directory |
| `cvcode` | — | Convert between encodings |
| `deadlock` | — | Encrypted password vault |
| `decode` | — | Decode hex, base64, URL, binary |
| `deinit` | — | Remove project files |
| `dl` | `download` | Download a file, resumably |
| `dns` | — | DNS lookup |
| `doctor` | — | Check the environment |
| `ds` | — | Search directory names |
| `encode` | — | Encode hex, base64, URL, binary |
| `exit` | `quit`, `esc` | Leave ntc |
| `explorer` | `nfe` | Full-screen file explorer |
| `fake` | — | Generate fake data |
| `fgo` | — | Find a file, jump to its directory |
| `fmt` | — | Convert json / toml / yaml |
| `fs` | — | Search file names |
| `fsc` | — | Search files and open one |
| `git` | — | Git shortcuts |
| `godrive` | `god` | Switch drive or mount |
| `gos` | — | Enter a subdirectory |
| `gosc` | — | Browse subdirectories continuously |
| `gs` | — | Search file contents |
| `head` | — | Print the first lines |
| `help` | — | Help |
| `http` | — | Make an HTTP request |
| `igcare` | — | Import/export ignore rules |
| `igcared` | — | Show ignore/care rules |
| `ignore` | — | Ignore directories, files, extensions |
| `image` | `img` | Show images in the terminal |
| `init` | — | Set up project files |
| `ipcfg` | — | Show IP configuration |
| `line` | — | Number lines |
| `local` | — | Manage `ntconfig.toml` |
| `locate` | — | Search files and directories |
| `math` | — | Evaluate expressions |
| `mkd` | — | Create directories |
| `mkf` | — | Create files |
| `mode` | — | Admin / normal / high-performance |
| `mv` | `move` | Move or rename |
| `ndb` | — | Browse SQLite databases |
| `ne` | `ntceditor` | The editor |
| `nms` | — | Scan media files |
| `nprintf` | — | Formatted output |
| `nsheet` | — | View spreadsheets |
| `nssh` | — | SSH profiles, exec, SFTP copy |
| `ntpkg` | — | Install language runtimes |
| `ntpx` | — | Run a package binary |
| `opencg` | `editcfg`, `editcg` | Open `config.toml` |
| `pathcp` | — | Copy the current path |
| `ping` | — | Ping a host |
| `plugin` | — | Manage plugins |
| `py_activate` | — | Activate a Python venv |
| `py_deactivate` | — | Deactivate it |
| `qel` | — | Query Eco Line (awk) |
| `qr` | — | Make and read QR codes |
| `qsc` | — | Quick command listener |
| `qur` | — | Query and replace text |
| `ral` | — | Run aliases |
| `ran` | — | Run tasks from `NTCRANFILE.toml` |
| `report` | — | Project reports |
| `resetcg` | `reset-config` | Reset config |
| `restorecg` | `restore-config` | Restore config backup |
| `rev` | — | Reverse lines |
| `rmd` | — | Delete directories |
| `rmf` | — | Delete files |
| `rnmd` | — | Rename a directory |
| `rnmf` | — | Rename a file |
| `run` | `r` | Run a full command line |
| `say` | — | Print text |
| `scan` | — | Scan extensions, ports, processes, web paths |
| `scr` | `script` | Run `.ntc` scripts |
| `serve` | — | Serve over HTTP |
| `showcg` | — | Show the config overview |
| `showenv` | — | Show environment and PATH |
| `size` | — | Directory and file sizes |
| `skill` | — | Install AI skills |
| `skip` | — | Skip lines |
| `smtp` | — | Send email |
| `sort` | — | Sort lines |
| `spec` | — | Computer specifications |
| `sys` | `top` | Live system monitor |
| `syspath` | — | Manage the system PATH |
| `tail` | — | Print the last lines |
| `theme` | — | Manage themes |
| `time` | — | Timing and countdowns |
| `tl` | — | Count lines in files |
| `tmprt` | — | Temperature and weather |
| `todo` | `td` | Project todo list |
| `tp` | — | Teleports |
| `tpb` | — | Teleport back |
| `trace` | `tracert`, `traceroute` | Trace route |
| `trim` | — | Strip a pattern |
| `tutorial` | `guide` | Guided lessons |
| `txtc` | — | Copy file content |
| `txtf` | — | Display file content |
| `ui` | — | *Removed* — reports its own removal |
| `up` | `upload` | Upload a file |
| `uptimi` | — | Uptime and load |
| `user` | — | Manage OS accounts |
| `usrpath` | — | Manage the user PATH |
| `version` | — | Version |
| `view` | — | Directory and file trees |
| `viewd` | — | Directories only |
| `viewf` | — | Files only |
| `views` | — | Flat listing (the `ls` equivalent) |
| `where` | — | Show ntc paths, or find a binary |
| `wi` | — | Live file-change feed |

118 commands. Aliases that are not listed here: `b`→`back`, `cfg`→`config`,
`esc`/`quit`→`exit`, `god`→`godrive`, `guide`→`tutorial`, `img`→`image`,
`move`→`mv`, `nfe`→`explorer`, `ntceditor`→`ne`, `r`→`run`, `script`→`scr`,
`td`→`todo`, `top`→`sys`, `tracert`/`traceroute`→`trace`, `upload`→`up`,
`download`→`dl`, `editcg`/`editcfg`→`opencg`, `reset-config`→`resetcg`,
`restore-config`→`restorecg`.

---

*For how ntc is built, see [`ntc_250_sd_and_sa.md`](./ntc_250_sd_and_sa.md). To
contribute, see [`CONTRIBUTING.md`](./CONTRIBUTING.md).*
