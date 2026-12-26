export type ThemeColor =
  | string
  | { r: number; g: number; b: number }
  | { code: number }
  | { rgb: { r: number; g: number; b: number } }

export interface ThemeData {
  name: string
  author?: string | null
  description?: string | null
  syntax: Record<string, ThemeColor>
  shell: Record<string, ThemeColor>
  editor: Record<string, ThemeColor>
}

export interface EditorInfo {
  root: string
  platform: string
  version: string
  local_only: boolean
  auth_required: boolean
  theme: ThemeData
  themes: string[]
  nfe: {
    show_hidden: boolean
    sort: string
  }
}

export interface TreeNode {
  name: string
  path: string
  is_dir: boolean
  is_symlink: boolean
  size: number
  mtime: number
  hidden: boolean
  ignored: boolean
  git: string | null
}

export interface TreeResponse {
  path: string
  entries: TreeNode[]
}

export interface FileData {
  path: string
  content: string
  encoding: string
  size: number
  mtime: number
  hash: string
  binary: boolean
  eol: string
}

export interface SearchMatch {
  file: string
  line: number
  text: string
}

export interface FindResult {
  path: string
  name: string
  score: number
}

export interface GitStatusResponse {
  is_repo: boolean
  branch: string
  ahead: number
  behind: number
  files: Array<{ path: string; status: string }>
}

export interface BlameLine {
  line: number
  commit: string
  author: string
  time: string
  summary: string
}

export interface CompleteItem {
  label: string
  name: string
  kind: string
  detail: string
  doc: string
}

export interface ExecResult {
  output: string
  code: number | null
}

export interface SessionTab {
  path: string
  cursor?: { line: number; column: number }
  scroll?: number
}

export interface SessionData {
  root?: string
  tabs?: SessionTab[]
  active?: string
}

export interface EditorTab {
  path: string | null
  name: string
  content: string
  savedContent: string
  dirty: boolean
  language: string
  encoding: string
  hash: string
  mtime: number
  binary: boolean
  eol: string
  loading?: boolean
  cursor?: { line: number; column: number }
  scrollTop?: number
}

export type Mode =
  | 'normal'
  | 'insert'
  | 'visual'
  | 'query'
  | 'command'
  | 'gmode'
  | 'help'
  | 'term'

export type SidebarView =
  | 'explorer'
  | 'search'
  | 'finder'
  | 'git'
  | 'run'
  | 'theme'
  | 'help'
  | 'settings'

export type PanelView = 'terminal' | 'run' | 'output'
