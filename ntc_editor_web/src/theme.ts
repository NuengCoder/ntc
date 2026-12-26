import type { ThemeColor, ThemeData } from './types'

const ANSI: Record<string, string> = {
  black: '#1e1e1e',
  red: '#cd3131',
  green: '#0dbc79',
  yellow: '#e5e510',
  blue: '#2472c8',
  magenta: '#bc3fbc',
  cyan: '#11a8cd',
  white: '#e5e5e5',
  bright_black: '#666666',
  bright_red: '#f14c4c',
  bright_green: '#23d18b',
  bright_yellow: '#f5f543',
  bright_blue: '#3b8eea',
  bright_magenta: '#d670d6',
  bright_cyan: '#29b8db',
  bright_white: '#ffffff',
  reset: '#cccccc',
}

function ansi256(code: number): string {
  if (code < 16) {
    const names = [
      'black',
      'red',
      'green',
      'yellow',
      'blue',
      'magenta',
      'cyan',
      'white',
      'bright_black',
      'bright_red',
      'bright_green',
      'bright_yellow',
      'bright_blue',
      'bright_magenta',
      'bright_cyan',
      'bright_white',
    ]
    return ANSI[names[code]] || '#cccccc'
  }
  if (code < 232) {
    const n = code - 16
    const r = Math.floor(n / 36)
    const g = Math.floor((n % 36) / 6)
    const b = n % 6
    const c = (v: number) => (v === 0 ? 0 : 55 + v * 40)
    return `rgb(${c(r)}, ${c(g)}, ${c(b)})`
  }
  const gray = (code - 232) * 10 + 8
  return `rgb(${gray}, ${gray}, ${gray})`
}

export function colorToCss(c: ThemeColor | undefined, fallback: string): string {
  if (c === undefined || c === null) return fallback
  if (typeof c === 'string') return ANSI[c] || fallback
  if ('r' in c && 'g' in c && 'b' in c) return `rgb(${c.r}, ${c.g}, ${c.b})`
  if ('rgb' in c) {
    const { r, g, b } = (c as { rgb: { r: number; g: number; b: number } }).rgb
    return `rgb(${r}, ${g}, ${b})`
  }
  if ('code' in c) return ansi256(c.code)
  if ('ansi' in c) return ansi256((c as { ansi: { code: number } }).ansi.code)
  return fallback
}

function pick(
  obj: Record<string, ThemeColor> | undefined,
  keys: string[],
  fallback: string,
): string {
  if (!obj) return fallback
  for (const k of keys) {
    if (obj[k] !== undefined && obj[k] !== 'reset') {
      const v = colorToCss(obj[k], '')
      if (v) return v
    }
  }
  return fallback
}

export interface Palette {
  bg: string
  bgEditor: string
  bgSidebar: string
  bgPanel: string
  bgInput: string
  gutterBg: string
  fg: string
  fgMuted: string
  border: string
  statusBg: string
  statusFg: string
  accent: string
  accent2: string
  accent3: string
  selection: string
  error: string
  warning: string
  success: string
  syntax: {
    keyword: string
    string: string
    comment: string
    number: string
    type: string
    builtin: string
    function: string
    operator: string
    punctuation: string
    attribute: string
    macro: string
    regex: string
    tag: string
    constant: string
    normal: string
    lineNumber: string
  }
}

export function paletteFromTheme(theme: ThemeData | null | undefined): Palette {
  const e = theme?.editor
  const s = theme?.syntax
  const sh = theme?.shell
  const editorBg = pick(e, ['editor_bg'], '#1e1e1e')
  const sidebarBg = pick(e, ['sidebar_bg'], '#252526')
  const statusBg = pick(e, ['status_bg'], '#007acc')
  const fg = pick(e, ['status_text', 'hint_text'], '#d4d4d4')
  const accent = pick(sh, ['info', 'prompt_path'], '#11a8cd')
  const accent2 = pick(s, ['keyword', 'function'], '#c586c0')
  return {
    bg: '#181818',
    bgEditor: editorBg,
    bgSidebar: sidebarBg,
    bgPanel: pick(e, ['run_panel_bg', 'sidebar_bg'], '#1e1e1e'),
    bgInput: pick(e, ['text_field_bg'], '#3c3c3c'),
    gutterBg: pick(e, ['gutter_bg'], editorBg),
    fg: pick(s, ['normal'], '#d4d4d4'),
    fgMuted: pick(s, ['muted'], '#8a8a8a'),
    border: pick(e, ['border'], '#3c3c3c'),
    statusBg,
    statusFg: pick(e, ['status_text'], '#ffffff'),
    accent,
    accent2,
    accent3: pick(sh, ['warning'], '#e5e510'),
    selection: pick(e, ['selection_bg'], '#264f78'),
    error: pick(sh, ['error'], '#f14c4c'),
    warning: pick(sh, ['warning'], '#cca700'),
    success: pick(sh, ['success'], '#23d18b'),
    syntax: {
      keyword: pick(s, ['keyword'], '#569cd6'),
      string: pick(s, ['string'], '#ce9178'),
      comment: pick(s, ['comment'], '#6a9955'),
      number: pick(s, ['number'], '#b5cea8'),
      type: pick(s, ['type'], '#4ec9b0'),
      builtin: pick(s, ['builtin'], '#4ec9b0'),
      function: pick(s, ['function'], '#dcdcaa'),
      operator: pick(s, ['operator'], '#d4d4d4'),
      punctuation: pick(s, ['punctuation'], '#d4d4d4'),
      attribute: pick(s, ['attribute'], '#9cdcfe'),
      macro: pick(s, ['macro_token'], '#c586c0'),
      regex: pick(s, ['regex'], '#d16969'),
      tag: pick(s, ['tag'], '#569cd6'),
      constant: pick(s, ['constant'], '#4fc1ff'),
      normal: pick(s, ['normal'], '#d4d4d4'),
      lineNumber: pick(s, ['line_number', 'muted'], '#858585'),
    },
  }
}

export function applyPaletteToCss(p: Palette) {
  const root = document.documentElement
  const vars: Record<string, string> = {
    '--bg': p.bg,
    '--bg-editor': p.bgEditor,
    '--bg-sidebar': p.bgSidebar,
    '--bg-panel': p.bgPanel,
    '--bg-input': p.bgInput,
    '--gutter-bg': p.gutterBg,
    '--fg': p.fg,
    '--fg-muted': p.fgMuted,
    '--border': p.border,
    '--status-bg': p.statusBg,
    '--status-fg': p.statusFg,
    '--accent': p.accent,
    '--accent2': p.accent2,
    '--accent3': p.accent3,
    '--selection': p.selection,
    '--error': p.error,
    '--warning': p.warning,
    '--success': p.success,
    '--syntax-keyword': p.syntax.keyword,
    '--syntax-string': p.syntax.string,
    '--syntax-comment': p.syntax.comment,
    '--syntax-number': p.syntax.number,
    '--syntax-type': p.syntax.type,
    '--syntax-builtin': p.syntax.builtin,
    '--syntax-function': p.syntax.function,
    '--syntax-operator': p.syntax.operator,
    '--syntax-punctuation': p.syntax.punctuation,
    '--syntax-attribute': p.syntax.attribute,
    '--syntax-macro': p.syntax.macro,
    '--syntax-regex': p.syntax.regex,
    '--syntax-tag': p.syntax.tag,
    '--syntax-constant': p.syntax.constant,
    '--syntax-normal': p.syntax.normal,
    '--syntax-line-number': p.syntax.lineNumber,
  }
  for (const [k, v] of Object.entries(vars)) root.style.setProperty(k, v)
}

export function monacoTheme(p: Palette) {
  const hex = (c: string) => `#${strip(c)}`
  return {
    base: 'vs-dark' as const,
    inherit: true,
    rules: [
      { token: 'comment', foreground: strip(p.syntax.comment), fontStyle: 'italic' },
      { token: 'keyword', foreground: strip(p.syntax.keyword) },
      { token: 'string', foreground: strip(p.syntax.string) },
      { token: 'number', foreground: strip(p.syntax.number) },
      { token: 'type', foreground: strip(p.syntax.type) },
      { token: 'identifier', foreground: strip(p.syntax.normal) },
      { token: 'delimiter', foreground: strip(p.syntax.punctuation) },
      { token: 'operator', foreground: strip(p.syntax.operator) },
      { token: 'tag', foreground: strip(p.syntax.tag) },
      { token: 'attribute.name', foreground: strip(p.syntax.attribute) },
      { token: 'attribute.value', foreground: strip(p.syntax.string) },
      { token: 'metatag', foreground: strip(p.syntax.macro) },
      { token: 'annotation', foreground: strip(p.syntax.macro) },
      { token: 'regexp', foreground: strip(p.syntax.regex) },
      { token: 'constant', foreground: strip(p.syntax.constant) },
      { token: 'predefined', foreground: strip(p.syntax.builtin) },
      { token: 'function', foreground: strip(p.syntax.function) },
    ],
    colors: {
      'editor.background': hex(p.bgEditor),
      'editor.foreground': hex(p.syntax.normal),
      'editor.lineHighlightBackground': hex(shade(p.bgEditor, 8)),
      'editor.selectionBackground': hex(p.selection),
      'editorCursor.foreground': hex(p.accent),
      'editorLineNumber.foreground': hex(p.syntax.lineNumber),
      'editorLineNumber.activeForeground': hex(p.fg),
      'editorGutter.background': hex(p.gutterBg),
      'editorWidget.background': hex(p.bgPanel),
      'editorWidget.border': hex(p.border),
      'editorSuggestWidget.background': hex(p.bgPanel),
      'editorSuggestWidget.selectedBackground': hex(shade(p.bgPanel, 18)),
      'editorHoverWidget.background': hex(p.bgPanel),
      'input.background': hex(p.bgInput),
    },
  }
}

function strip(hex: string): string {
  const h = hex.trim()
  if (h.startsWith('#')) {
    let s = h.slice(1)
    if (s.length === 3)
      s = s
        .split('')
        .map((c) => c + c)
        .join('')
    return s.slice(0, 6)
  }
  const m = h.match(/rgba?\((\d+)[,\s]+(\d+)[,\s]+(\d+)/)
  if (m) {
    const to = (x: string) => Number(x).toString(16).padStart(2, '0')
    return to(m[1]) + to(m[2]) + to(m[3])
  }
  return 'd4d4d4'
}

export function shade(color: string, amount: number): string {
  const hex = strip(color)
  if (!/^[0-9a-fA-F]{6}$/.test(hex)) return '#2a2d2e'
  const clamp = (v: number) => Math.max(0, Math.min(255, v))
  const r = clamp(parseInt(hex.slice(0, 2), 16) + amount)
  const g = clamp(parseInt(hex.slice(2, 4), 16) + amount)
  const b = clamp(parseInt(hex.slice(4, 6), 16) + amount)
  return `#${[r, g, b].map((v) => v.toString(16).padStart(2, '0')).join('')}`
}
