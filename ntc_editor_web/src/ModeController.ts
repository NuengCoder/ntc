import type { Mode } from './types'

export const COMMANDS: string[] = [
  'w',
  'wq',
  'q',
  'q!',
  'e!',
  'e',
  'ne',
  'ne --init',
  'ne --super',
  'touch',
  'mkf',
  'mkdir',
  'mkd',
  'rmd',
  'rmf',
  'cd',
  'back',
  'gosc',
  'gos',
  'gs',
  'theme',
  'git diff',
  'git blame',
  'tp',
  'auto',
  'syntax',
  'lsp',
  'run',
  '!',
  'help',
  'qal',
  'undo',
  'redo',
]

export const QUERY_COMMANDS: string[] = [
  '/s',
  '/l',
  '/sa',
  '/sal',
  '/sl',
  '/rp',
  '/c',
  '/cs',
  '/add',
  '/rm',
  '/set',
  '/z',
  '/up',
  '/low',
  '/undo',
  '/redo',
  '/qal',
  '/help',
  '/exit',
  '/quit',
]

/** TUI Gmode completion list, in TUI order. */
export const GMODE_COMMANDS: string[] = [
  't',
  'T',
  'qt',
  'aqt',
  'q',
  'u',
  'r',
  'i',
  'v',
  'e',
  'n',
  'm',
]

export function gmodeCompletions(input: string): string[] {
  if (input.startsWith('n ') || input.startsWith('m ')) return []
  return GMODE_COMMANDS.filter((c) => c.startsWith(input))
}

export const ENCODINGS: string[] = [
  'utf-8',
  'utf-16le',
  'utf-16be',
  'windows-1252',
  'iso-8859-1',
  'windows-1251',
  'koi8-r',
  'shift_jis',
  'euc-jp',
  'gbk',
  'gb18030',
  'big5',
  'euc-kr',
  'utf-8-bom',
]

function commandSource(kind: string): string[] {
  if (kind === 'query') return QUERY_COMMANDS
  if (kind === 'command') return COMMANDS
  if (kind === 'gmode') return GMODE_COMMANDS
  if (kind === 'encoding') return ENCODINGS
  return []
}

/** Suggestion list for a prompt (first token match, or verb prefix in Gmode). */
export function promptCompletions(kind: string, value: string): string[] {
  if (kind === 'gmode') return gmodeCompletions(value)
  if (kind === 'line' || kind === 'create-file' || kind === 'create-dir') return []
  const source = commandSource(kind)
  const q = value.trim().toLowerCase()
  if (!q) return source.slice(0, 12)
  if (kind === 'encoding') {
    return ENCODINGS.filter((e) => e.toLowerCase().startsWith(q)).slice(0, 12)
  }
  const first = q.split(/\s+/)[0]
  return source.filter((s) => s.toLowerCase().startsWith(first)).slice(0, 12)
}

/** Ghost-hint suffix: the rest of the first completion when it extends the input. */
export function promptGhost(kind: string, value: string): string {
  if (!value) return ''
  if (kind === 'encoding') {
    const hit = promptCompletions(kind, value)[0]
    if (hit && hit.toLowerCase().startsWith(value.toLowerCase())) return hit.slice(value.length)
    return ''
  }
  if (kind === 'gmode' || kind === 'line' || kind === 'create-file' || kind === 'create-dir') {
    const hit = promptCompletions(kind, value)[0]
    if (hit && hit.startsWith(value)) return hit.slice(value.length)
    return ''
  }
  if (value.includes(' ')) return ''
  const hit = promptCompletions(kind, value)[0]
  if (hit && hit.toLowerCase().startsWith(value.toLowerCase())) return hit.slice(value.length)
  return ''
}

export interface KeyMods {
  ctrl: boolean
  alt: boolean
  shift: boolean
}

/** Map a Normal-mode key to a TUI action name (modes/normal.rs). */
export function normalAction(key: string, mods: KeyMods): string | null {
  const { ctrl, alt, shift } = mods
  if (ctrl && alt) return null
  if (alt) {
    if (key === 'ArrowLeft') return 'pan-left'
    if (key === 'ArrowRight') return 'pan-right'
    return null
  }
  if (ctrl) {
    if (key === 'h' || key === 'H' || key === 'a' || key === 'A' || key === 'ArrowLeft') return 'word-left'
    if (key === 'l' || key === 'L' || key === 'd' || key === 'D' || key === 'ArrowRight') return 'word-right'
    if (key === 'Home') return 'file-start'
    if (key === 'End') return 'file-end'
    return null
  }
  if (shift) {
    if (key === 'ArrowLeft' || key === 'h' || key === 'H' || key === 'a' || key === 'A') return 'extend-left'
    if (key === 'ArrowRight' || key === 'l' || key === 'L' || key === 'd' || key === 'D') return 'extend-right'
    if (key === 'ArrowUp' || key === 'k' || key === 'K' || key === 'w' || key === 'W') return 'extend-up'
    if (key === 'ArrowDown' || key === 'j' || key === 'J' || key === 's' || key === 'S') return 'extend-down'
    if (key === 'Home') return 'extend-line-start'
    if (key === 'End') return 'extend-line-end'
    // Other Shift+letter keys fall through: the uppercase twin is the verb
    // (Shift+I -> I -> insert), like the TUI's bare uppercase keys.
  }
  switch (key) {
    case 'i':
    case 'I':
      return 'insert'
    case 'v':
    case 'V':
      return 'visual'
    case 'q':
    case 'Q':
      return 'query'
    case 'x':
    case 'X':
      return 'save'
    case 'n':
    case 'N':
      return 'new-file'
    case 'm':
    case 'M':
      return 'new-dir'
    case 'e':
    case 'E':
      return 'explorer'
    case 'f':
    case 'F':
      return 'search'
    case 'b':
    case 'B':
      return 'finder'
    case 't':
    case 'T':
      return 'terminal'
    case 'u':
    case 'U':
      return 'encoding'
    case 'g':
    case 'G':
      return 'gmode'
    case ':':
    case ';':
      return 'command'
    case '?':
      return 'help'
    case '0':
      return 'quit'
    case 'Escape':
      return 'clear'
    case 'c':
    case 'C':
      return 'copy'
    case 'h':
    case 'H':
    case 'a':
    case 'A':
    case 'ArrowLeft':
      return 'left'
    case 'l':
    case 'L':
    case 'd':
    case 'D':
    case 'ArrowRight':
      return 'right'
    case 'k':
    case 'K':
    case 'w':
    case 'W':
    case 'ArrowUp':
      return 'up'
    case 'j':
    case 'J':
    case 's':
    case 'S':
    case 'ArrowDown':
      return 'down'
    case 'Home':
      return 'home-toggle'
    case 'End':
      return 'line-end'
    case 'PageUp':
      return 'page-up'
    case 'PageDown':
      return 'page-down'
    default:
      return null
  }
}

export const NORMAL_HINT =
  ' ?=help  i=insert v=visual f=find b=files e=nfe t=term g=gmode x=save n=file m=dir c=copy Sh=select :cmd 0=exit'

export const GMODE_HINT =
  'g  t/T=tabs t<n>=goto tab qt/aqt=close N=goto q=exit u=undo r=redo n=file m=dir i=insert v=visual e=nfe Enter=run Tab=next hint →=accept Esc=cancel'

export const QUERY_HINT =
  'Query: /s next /l goto /sa all /sal lines /sl line /rp replace /add /rm /set /z cursors /up /low /qal /c clear · Enter=run ;=chain Tab=next hint →=accept Esc=cancel'

export const VISUAL_HINT =
  ' hjkl=move Sh=select i=insert s=save ^L=line d=next q=query w=clear u=undo r=redo a=all c=copy x=cut p=paste Esc=exit'

export const INSERT_HINT =
  ' Insert — Esc=normal ^Q=normal ^G=gmode ^W=visual ^E=nfe ^T=term ^F=find ^B=files ^:=cmd ^S=save ^Z=undo ^R=redo'

export const COMMAND_HINT = ' Enter=exec Tab=next hint →=accept ←→=caret Esc=cancel'

export const RESERVED_QUERY_VERBS: string[] = [
  's', 'l', 'sa', 'sal', 'sl', 'rp', 'c', 'cs', 'add', 'rm', 'set', 'z',
  'upper', 'up', 'lower', 'low', 'undo', 'redo', 'exit', 'quit', 'help', 'qal',
]

export function isReservedQueryVerb(name: string): boolean {
  return RESERVED_QUERY_VERBS.some((v) => v.toLowerCase() === name.toLowerCase())
}

/** Split a query line on `;` (quotes respected). */
export function splitQueryChain(input: string): string[] {
  const out: string[] = []
  let cur = ''
  let quoted = false
  for (let i = 0; i < input.length; i++) {
    const ch = input[i]
    if (ch === '"') quoted = !quoted
    if (ch === ';' && !quoted) {
      const t = cur.trim()
      if (t) out.push(t)
      cur = ''
      continue
    }
    cur += ch
  }
  const t = cur.trim()
  if (t) out.push(t)
  return out
}

/** Split args on whitespace, keeping "quoted groups" together (quotes stripped). */
export function splitQuotedArgs(s: string): string[] {
  const out: string[] = []
  let cur = ''
  let inQuotes = false
  let hasToken = false
  for (const ch of s) {
    if (ch === '"') {
      inQuotes = !inQuotes
      hasToken = true
      continue
    }
    if (/\s/.test(ch) && !inQuotes) {
      if (hasToken) {
        out.push(cur)
        cur = ''
        hasToken = false
      }
      continue
    }
    cur += ch
    hasToken = true
  }
  if (hasToken) out.push(cur)
  return out
}

export function unquoteArg(s: string): string {
  const t = s.trim()
  if (t.length >= 2 && t.startsWith('"') && t.endsWith('"')) return t.slice(1, -1)
  return t
}

export function modeHint(mode: Mode): string {
  switch (mode) {
    case 'normal':
      return NORMAL_HINT
    case 'gmode':
      return GMODE_HINT
    case 'query':
      return QUERY_HINT
    case 'visual':
      return VISUAL_HINT
    case 'insert':
      return INSERT_HINT
    case 'command':
      return COMMAND_HINT
    case 'term':
      return ' Term — Esc=normal (closes terminal)'
    default:
      return ''
  }
}

export const MODE_LABELS: Record<Mode, string> = {
  normal: 'NORMAL',
  insert: 'INSERT',
  visual: 'VISUAL',
  query: 'QUERY',
  command: 'COMMAND',
  gmode: 'GMODE',
  help: 'HELP',
  term: 'TERM',
}

const EXT_LANGUAGE: Record<string, string> = {
  rs: 'rust',
  py: 'python', pyw: 'python', pyx: 'python', pyi: 'python', ipynb: 'python',
  js: 'javascript', mjs: 'javascript', cjs: 'javascript', jsx: 'javascript',
  ts: 'typescript', tsx: 'typescript', mts: 'typescript', cts: 'typescript',
  go: 'go',
  c: 'c', h: 'c',
  cpp: 'cpp', cc: 'cpp', cxx: 'cpp', 'c++': 'cpp', hpp: 'cpp', hh: 'cpp', hxx: 'cpp',
  ino: 'cpp', tpp: 'cpp', cu: 'cpp', cuh: 'cpp', ipp: 'cpp', obj: 'cpp',
  cs: 'csharp', csx: 'csharp', cshtml: 'csharp', razor: 'csharp',
  java: 'java', jsp: 'java', jspx: 'java', tag: 'java',
  kt: 'kotlin', kts: 'kotlin', ktm: 'kotlin',
  swift: 'swift', dart: 'dart',
  rb: 'ruby', rbw: 'ruby', gemspec: 'ruby',
  sh: 'shell', bash: 'shell', zsh: 'shell', ksh: 'shell', fish: 'shell', csh: 'shell', tcsh: 'shell',
  lua: 'lua',
  php: 'php', phtml: 'php', php3: 'php', php4: 'php', php5: 'php', php7: 'php', phps: 'php',
  pl: 'perl', pm: 'perl', t: 'perl',
  ex: 'elixir', exs: 'elixir',
  scala: 'scala', sc: 'scala', sbt: 'scala',
  clj: 'clojure', cljs: 'clojure', cljc: 'clojure', edn: 'clojure',
  r: 'r', rmd: 'r', rnw: 'r',
  jl: 'julia',
  wgsl: 'wgsl',
  proto: 'proto',
  xml: 'xml', xsd: 'xml', xsl: 'xml', xslt: 'xml', svg: 'xml', plist: 'xml', rss: 'xml',
  atom: 'xml', xaml: 'xml', gpx: 'xml', kml: 'xml', wsdl: 'xml', dtd: 'xml', xul: 'xml',
  csproj: 'xml', vbproj: 'xml', fsproj: 'xml', props: 'xml', targets: 'xml',
  yml: 'yaml', yaml: 'yaml',
  html: 'html', htm: 'html', xhtml: 'html', xht: 'html', svelte: 'html', astro: 'html',
  vue: 'html', ejs: 'html', jinja: 'html', jinja2: 'html', j2: 'html',
  hbs: 'handlebars', handlebars: 'handlebars', mustache: 'handlebars',
  pug: 'pug', jade: 'pug', liquid: 'liquid', twig: 'twig',
  json: 'json', jsonc: 'json', json5: 'json', jsonl: 'json', ndjson: 'json', geojson: 'json', har: 'json',
  md: 'markdown', markdown: 'markdown', mdown: 'markdown', mkd: 'markdown', mdwn: 'markdown',
  mdx: 'mdx', rst: 'restructuredtext', adoc: 'markdown', asciidoc: 'markdown', org: 'markdown',
  textile: 'markdown', creole: 'markdown',
  txt: 'txt', text: 'txt', log: 'txt', gradle: 'txt',
  mod: 'gomod', sum: 'gomod',
  sql: 'sql', psql: 'sql', mysql: 'sql', pgsql: 'sql', plsql: 'sql', tsql: 'sql',
  fs: 'fsharp', fsi: 'fsharp', fsx: 'fsharp', fsscript: 'fsharp',
  graphql: 'graphql', gql: 'graphql', graphqls: 'graphql',
  css: 'css', scss: 'scss', less: 'less', sass: 'scss', qss: 'css',
  bat: 'bat', cmd: 'bat',
  ps1: 'powershell', psm1: 'powershell', psd1: 'powershell', pssc: 'powershell',
  env: 'ini', gitignore: 'ini', dockerignore: 'ini', hgignore: 'ini', editorconfig: 'ini',
  toml: 'ini', ini: 'ini', cfg: 'ini', conf: 'ini', properties: 'ini', nix: 'ini', ron: 'ini',
  hjson: 'ini', service: 'ini', socket: 'ini', timer: 'ini', target: 'ini', mount: 'ini', path: 'ini',
  hcl: 'hcl', tf: 'hcl', tfvars: 'hcl', nomad: 'hcl',
  ntc: 'ntc',
  ral: 'ini', ntc_ral: 'ini', igcare: 'ini', ntc_igcare: 'ini',
  math: 'ntc', ntc_theme: 'ini', ntc_fake: 'ini',
  iss: 'innosetup', lock: 'ini',
  mq4: 'mql4', mq5: 'mql5', mqh: 'mql',
  dockerfile: 'dockerfile',
}

const NAME_LANGUAGE: Record<string, string> = {
  '.bashrc': 'shell',
  '.bash_profile': 'shell',
  '.bash_login': 'shell',
  '.bash_logout': 'shell',
  '.bash_aliases': 'shell',
  '.bash_functions': 'shell',
  '.zshrc': 'shell',
  '.zprofile': 'shell',
  '.zshenv': 'shell',
  '.zlogin': 'shell',
  '.zlogout': 'shell',
  '.profile': 'shell',
  '.kshrc': 'shell',
  '.mkshrc': 'shell',
  '.shrc': 'shell',
  'pkgbuild': 'shell',
  '.pam_environment': 'shell',
  '.vimrc': 'vim',
  '.nvimrc': 'vim',
  '.gvimrc': 'vim',
  '.exrc': 'vim',
  '_vimrc': 'vim',
  '_gvimrc': 'vim',
  'vimrc': 'vim',
  'gvimrc': 'vim',
  'init.vim': 'vim',
  'dockerfile': 'dockerfile',
  'containerfile': 'dockerfile',
  'cmakelists.txt': 'shell',
  'makefile': 'shell',
  'gnumakefile': 'shell',
  'bsdmakefile': 'shell',
  'ninja': 'shell',
  'meson.build': 'shell',
  'meson_options.txt': 'shell',
  'justfile': 'shell',
  'procfile': 'shell',
  'workspace': 'shell',
  'workspace.bazel': 'shell',
  'module.bazel': 'shell',
  'build.bazel': 'shell',
  'build': 'shell',
  'vagrantfile': 'ruby',
  'gemfile': 'ruby',
  'rakefile': 'ruby',
  'berksfile': 'ruby',
  'brewfile': 'ruby',
  'podfile': 'ruby',
  'fastfile': 'ruby',
  'appfile': 'ruby',
  'matchfile': 'ruby',
  'guardfile': 'ruby',
  'thorfile': 'ruby',
  'capfile': 'ruby',
  'puppetfile': 'ruby',
  'setup.py': 'python',
  'cargo.toml': 'ini',
  'pyproject.toml': 'ini',
  'setup.cfg': 'ini',
  'tox.ini': 'ini',
  'pytest.ini': 'ini',
  'mypy.ini': 'ini',
  'flake8': 'ini',
  '.env': 'ini',
  '.gitignore': 'ini',
  '.dockerignore': 'ini',
  '.npmignore': 'ini',
  '.eslintignore': 'ini',
  '.prettierignore': 'ini',
  '.gcloudignore': 'ini',
  '.hgignore': 'ini',
  '.editorconfig': 'ini',
  '.gitattributes': 'ini',
  '.gitmodules': 'ini',
  '.gitconfig': 'ini',
  '.npmrc': 'ini',
  '.yarnrc': 'ini',
  '.curlrc': 'ini',
  '.wgetrc': 'ini',
  '.netrc': 'ini',
  '.inputrc': 'ini',
  '.flake8': 'ini',
  '.pylintrc': 'ini',
  '.coveragerc': 'ini',
  '.rustfmt.toml': 'ini',
}

export function languageForPath(path: string | null): string {
  if (!path) return 'plaintext'
  const base = path.replace(/\\/g, '/').split('/').pop() || ''
  const lower = base.toLowerCase()
  if (NAME_LANGUAGE[lower]) return NAME_LANGUAGE[lower]
  if (lower.startsWith('.env.') || lower.startsWith('.env-')) return 'ini'
  const ext = lower.includes('.') ? lower.split('.').pop()! : ''
  return EXT_LANGUAGE[ext] || 'plaintext'
}

export function isScriptLanguage(path: string | null): boolean {
  if (!path) return false
  const p = path.toLowerCase()
  return (
    p.endsWith('.mq4') ||
    p.endsWith('.mq5') ||
    p.endsWith('.mqh') ||
    p.endsWith('.ntc')
  )
}

export interface BuiltinAlias {
  name: string
  command: string
  description: string
}

export const BUILTIN_ALIASES: BuiltinAlias[] = [
  { name: 'w', command: ':w', description: 'Save the active buffer' },
  { name: 'q', command: ':q', description: 'Close the active tab' },
  { name: 'wq', command: ':wq', description: 'Save and close the active tab' },
  { name: 'e!', command: ':e!', description: 'Reload the active file from disk' },
  { name: 'ne', command: ':ne', description: 'Create and open a file (use --init/--super)' },
  { name: 'touch', command: ':touch', description: 'Create an empty file' },
  { name: 'mkf', command: ':mkf', description: 'Create an empty file' },
  { name: 'mkdir', command: ':mkdir', description: 'Create a directory' },
  { name: 'mkd', command: ':mkd', description: 'Create a directory' },
  { name: 'rmf', command: ':rmf', description: 'Delete a file' },
  { name: 'rmd', command: ':rmd', description: 'Delete a directory' },
  { name: 'cd', command: ':cd', description: 'Change workspace root' },
  { name: 'back', command: ':back', description: 'Return to the previous workspace root' },
  { name: 'gs', command: ':gs', description: 'Search file contents' },
  { name: 'theme', command: ':theme', description: 'Switch the ntc theme' },
  { name: 'git diff', command: ':git diff', description: 'Show git diff for the active file' },
  { name: 'git blame', command: ':git blame', description: 'Show git blame for the active file' },
  { name: 'tp', command: ':tp', description: 'Jump to a teleport target (local files)' },
  { name: 'auto', command: ':auto', description: 'Toggle auto-save on exit' },
  { name: 'syntax', command: ':syntax', description: 'Toggle syntax highlighting' },
  { name: 'lsp', command: ':lsp', description: 'Toggle completion / language service' },
  { name: 'run', command: ':run', description: 'Run the active file through nerun.toml' },
  { name: '!', command: ':!', description: 'Execute a shell command in the workspace' },
  { name: 'help', command: ':help', description: 'Show key bindings and commands' },
]

export const NORMAL_HELP: Array<[string, string]> = [
  ['i / v / q', 'Insert / Visual / Query'],
  ['x / c', 'Save / copy (the selection, else the whole line)'],
  ['e / b', 'File explorer / fuzzy file finder'],
  ['f / t / u', 'In-file search / terminal panel / encoding picker'],
  ['n / m', 'New file / new directory (Enter creates, Esc cancels)'],
  ['g / Ctrl+J', 'Gmode prompt / jump to line'],
  [': or ;', 'Command mode'],
  ['? / 0', 'Help / quit (asks first if there are unsaved edits)'],
  ['h j k l', 'Move — also a=left s=down w=up d=right, and arrows'],
  ['Shift+dir', 'Extend selection'],
  ['Ctrl+h / Ctrl+l', 'Previous / next word (also Ctrl+Left/Right)'],
  ['Home / End', 'First non-blank <-> column 0 / line end'],
  ['Ctrl+Home / Ctrl+End', 'File start / file end'],
  ['PgUp / PgDn', 'Page up / page down'],
  ['Alt+Left / Alt+Right', 'Pan horizontally'],
  ['Esc', 'Clear extra cursors and status'],
  ['Ctrl+S / Ctrl+W', 'Save active file / close active tab (web)'],
]

export const GMODE_HELP: Array<[string, string]> = [
  ['t / T', 'Next / previous tab; t<N> / T<N> go to tab N'],
  ['qt / aqt', 'Close this tab / close all tabs'],
  ['n <name>', 'New file from the template, then open it'],
  ['m <name>', 'New directory'],
  ['<number>', 'Go to that line'],
  ['i / v / e', 'Insert / Visual / explorer'],
  ['u / r', 'Undo / redo'],
  ['q', 'Quit (asks when there are unsaved edits)'],
  ['Esc / Enter', 'Back to the previous mode / run the buffer'],
  ['Tab / → / End / Ctrl+E', 'Complete / accept the ghost hint'],
]

export const QUERY_HELP: Array<[string, string]> = [
  ['/s "text"', 'Select next occurrence (bare /s: word under cursor)'],
  ['/l N', 'Go to line N (cursor to line start)'],
  ['/sa "text"', 'Select all occurrences in buffer'],
  ['/sal', 'Select all lines'],
  ['/sl N | A B | A , B', 'Select line(s)'],
  ['/rp <f> <r>', 'Replace in selection (quote multi-word)'],
  ['/add <t> to #end|#start|#hm', 'Append / prepend on selected lines'],
  ['/rm <t> from #end|#start|#hm', 'Strip prefix / suffix on selected lines'],
  ['/set <p> to #end|#start|#hm', 'Align first occurrence on selected lines'],
  ['/z [#hm|#end|#start]', 'Add a cursor per selected line, then Insert'],
  ['/c or /cs', 'Clear selection'],
  ['/up / /low', 'UPPERCASE / lowercase selection (/upper /lower)'],
  ['/undo / /redo', 'Undo / redo'],
  ['/qal add|rm|info|edit|rnm|list|run', 'Query aliases'],
  ['/exit / /quit', 'Leave Query for the mode you came from'],
  ['/help', 'Open Help'],
]

export const VISUAL_HELP: Array<[string, string]> = [
  ['i', 'Enter Insert (keeps selection)'],
  ['s', 'Save'],
  ['u / r', 'Undo / redo'],
  ['c / x / p', 'Copy / cut / paste'],
  ['a', 'Select-all toggle'],
  ['y', 'Yank the current line'],
  ['Ctrl+L', 'Select the line'],
  ['d / w', 'Hop to the next occurrence / clear the lit marks'],
  ['Alt+k / Alt+j', 'Move the selected block up / down'],
  ['Alt+h / Alt+l', 'Dedent / indent the selected block'],
  ['Space / Backspace', 'Add / remove a space at the selection'],
  ['q / g / f / e / : / Ctrl+J', 'Query, gmode, search, explorer, command, jump'],
  ['Esc', 'Back to Normal'],
]

export const INSERT_HELP: Array<[string, string]> = [
  ['Esc / Ctrl+Q', 'Back to Normal'],
  ['Ctrl+G', 'Gmode (Esc returns to Insert)'],
  ['Ctrl+W / Ctrl+E / Ctrl+T', 'Visual / explorer / terminal'],
  ['Ctrl+F / Ctrl+B', 'In-file search / file finder'],
  ['Ctrl+: / Ctrl+;', 'Command mode'],
  ['Ctrl+Alt+Q', 'Query mode (Ctrl+Q variants may be browser-reserved)'],
  ['Ctrl+S / Ctrl+Z / Ctrl+R', 'Save / undo / redo'],
  ['Ctrl+D / Ctrl+K / Ctrl+L', 'Next occurrence / kill line / select line'],
  ['Alt+Up / Alt+Down', 'Move line up / down'],
  ['Tab / Shift+Tab', 'Indent / dedent'],
]

export const WEB_DIFFERENCES: string[] = [
  'The browser owns some Ctrl shortcuts (Ctrl+W closes the tab, Ctrl+T / Ctrl+N open tabs, Ctrl+F page find). The editor tries to intercept them; the menu and buttons always work.',
  'Quit (0 / gmode q) asks about unsaved edits, then asks you to close the browser tab; the page cannot force-close itself.',
  'File search (f) opens the in-file find widget. Project search is :gs and the Search sidebar.',
  'Explorer (e) shows the sidebar tree. Create file (n) and create directory (m) use an inline prompt like the TUI.',
  'Ctrl+B toggles the sidebar outside Insert; inside Insert it opens the file finder.',
]
