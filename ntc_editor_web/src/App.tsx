import { useCallback, useEffect, useMemo, useRef, useState, type MouseEvent as ReactMouseEvent } from 'react'
import { api, ApiError } from './api'
import type {
  EditorInfo,
  EditorTab,
  Mode,
  PanelView,
  SessionData,
  SidebarView,
  ThemeData,
} from './types'
import { applyPaletteToCss, paletteFromTheme, type Palette } from './theme'
import {
  ENCODINGS,
  isReservedQueryVerb,
  languageForPath,
  MODE_LABELS,
  modeHint,
  normalAction,
  promptCompletions,
  promptGhost,
  splitQuotedArgs,
  splitQueryChain,
  unquoteArg,
} from './ModeController'
import monaco from './monacoSetup'
import EditorPane from './components/EditorPane'
import Explorer from './components/Explorer'
import Tabs from './components/Tabs'
import TerminalPanel, { type TerminalHandle } from './components/TerminalPanel'
import { ConfirmDialog, InputDialog } from './components/Dialogs'
import {
  FileFinderPanel,
  GitPanel,
  HelpPanel,
  RunPanel,
  SearchPanel,
  ThemePanel,
} from './components/panels'

type Editor = import('monaco-editor').editor.IStandaloneCodeEditor
type PromptKind =
  | 'command'
  | 'query'
  | 'line'
  | 'gmode'
  | 'create-file'
  | 'create-dir'
  | 'encoding'
type GmodeResult = 'stay' | 'normal' | 'exit' | 'insert' | 'visual'
type ModalState =
  | { kind: 'input'; title: string; initial: string; resolve: (value: string | null) => void }
  | { kind: 'confirm'; title: string; message: string; resolve: (value: boolean) => void }
interface PromptState {
  kind: PromptKind
  value: string
}

const MAX_TABS = 32
const WELCOME = [
  '# ntc editor — web',
  '',
  'A full browser workbench for the ntc editor:',
  '',
  '- **Explorer** (nfe-style tree, create/rename/delete, templates, git badges)',
  '- **Tabs + Monaco** with Normal / Insert / Visual / Query / Command / Gmode',
  '- **Terminal** connected to an embedded ntc shell',
  '- **Search**, **File finder**, **Git diff/blame**, **Run**, **Color theme** and **Help**',
  '',
  'Normal mode keys: i insert · v visual · q query · : command · g gmode · x save',
  'n new file · m new folder · e explorer · b finder · f search · t terminal · u encoding',
  'h j k l or a w s d to move · Shift+direction to select · 0 quit · ? help',
  '',
  'Use the Explorer on the left to open a file, or press `:` and type `help`.',
  '',
].join('\n')

function welcomeTab(): EditorTab {
  return {
    path: null,
    name: 'Welcome',
    content: WELCOME,
    savedContent: WELCOME,
    dirty: false,
    language: 'markdown',
    encoding: 'utf-8',
    hash: '',
    mtime: 0,
    binary: false,
    eol: 'lf',
  }
}

function baseName(path: string): string {
  const parts = path.replace(/\\/g, '/').split('/')
  return parts[parts.length - 1] || path
}

function normPath(p: string): string {
  return p.replace(/\\/g, '/').replace(/\/+$/, '').toLowerCase()
}

function tokenizeLine(input: string): string[] {
  const out: string[] = []
  let cur = ''
  let quoted = false
  let quote = ''
  for (let i = 0; i < input.length; i++) {
    const ch = input[i]
    if (quoted) {
      if (ch === '\\' && i + 1 < input.length) {
        cur += input[++i]
      } else if (ch === quote) {
        quoted = false
      } else {
        cur += ch
      }
      continue
    }
    if (ch === '"' || ch === "'") {
      quoted = true
      quote = ch
    } else if (/\s/.test(ch)) {
      if (cur) {
        out.push(cur)
        cur = ''
      }
    } else {
      cur += ch
    }
  }
  if (cur) out.push(cur)
  return out
}

function loadAliases(): Record<string, string> {
  try {
    const raw = localStorage.getItem('ntc_editor_aliases')
    if (!raw) return {}
    const parsed = JSON.parse(raw) as unknown
    if (parsed && typeof parsed === 'object') return parsed as Record<string, string>
  } catch {
    /* ignore */
  }
  return {}
}

export default function App() {
  const [info, setInfo] = useState<EditorInfo | null>(null)
  const [palette, setPalette] = useState<Palette>(() => paletteFromTheme(null))
  const [themes, setThemes] = useState<string[]>([])
  const [themeName, setThemeName] = useState('default')
  const [root, setRoot] = useState('')
  const [tabs, setTabs] = useState<EditorTab[]>(() => [welcomeTab()])
  const [activePath, setActivePath] = useState<string | null>(null)
  const [sidebarView, setSidebarView] = useState<SidebarView>('explorer')
  const [sidebarVisible, setSidebarVisible] = useState(true)
  const [bottomVisible, setBottomVisible] = useState(true)
  const [bottomView, setBottomView] = useState<PanelView>('terminal')
  const [mode, setMode] = useState<Mode>('normal')
  const prevModeRef = useRef<Mode>('normal')
  const [wordWrap, setWordWrap] = useState(false)
  const [refreshKey, setRefreshKey] = useState(0)
  const [statusText, setStatusText] = useState('Ready')
  const [statusError, setStatusError] = useState(false)
  const [outputLog, setOutputLog] = useState<string[]>([])
  const [prompt, setPrompt] = useState<PromptState | null>(null)
  const [modal, setModal] = useState<ModalState | null>(null)
  const [gitBranch, setGitBranch] = useState('')
  const [sidebarWidth, setSidebarWidth] = useState(260)
  const [bottomHeight, setBottomHeight] = useState(260)

  const editorRef = useRef<Editor | null>(null)
  const terminalRef = useRef<TerminalHandle | null>(null)
  const tabsRef = useRef<EditorTab[]>(tabs)
  const activeRef = useRef<string | null>(activePath)
  const modeRef = useRef<Mode>(mode)
  const rootRef = useRef(root)
  const infoRef = useRef<EditorInfo | null>(info)
  const promptRef = useRef<PromptState | null>(prompt)
  const modalRef = useRef<ModalState | null>(modal)
  const rootHistoryRef = useRef<string[]>([])
  const yankRef = useRef('')
  const yankLinewiseRef = useRef(false)
  const promptInputRef = useRef<HTMLInputElement | null>(null)
  const visualMarksRef = useRef<string[]>([])
  const aliasesRef = useRef<Record<string, string>>(loadAliases())
  const restoredRef = useRef(false)
  const errorTimerRef = useRef<number | undefined>(undefined)

  tabsRef.current = tabs
  activeRef.current = activePath
  modeRef.current = mode
  rootRef.current = root
  infoRef.current = info
  promptRef.current = prompt
  modalRef.current = modal

  const applyMode = useCallback((next: Mode, prev?: Mode) => {
    if (prev !== undefined) prevModeRef.current = prev
    modeRef.current = next
    setMode(next)
  }, [])

  const updatePrompt = useCallback((next: PromptState | null) => {
    promptRef.current = next
    setPrompt(next)
  }, [])

  // TUI `prev_mode`: clear it back to Normal when consumed.
  const returnToPrevMode = useCallback(() => {
    const prev = prevModeRef.current
    prevModeRef.current = 'normal'
    updatePrompt(null)
    const target: Mode = prev === 'gmode' || prev === 'query' || prev === 'command' ? 'normal' : prev
    applyMode(target)
    window.setTimeout(() => {
      editorRef.current?.focus()
    }, 0)
  }, [applyMode, updatePrompt])
  const pushOutput = useCallback((text: string) => {
    setOutputLog((prev) => [...prev.slice(-199), text])
  }, [])

  const setStatus = useCallback(
    (msg: string, error = false) => {
      setStatusText(msg)
      setStatusError(error)
      if (error) pushOutput(`[error] ${msg}`)
    },
    [pushOutput],
  )

  const promptInput = useCallback((title: string, initial = '') => {
    return new Promise<string | null>((resolve) => {
      setModal({ kind: 'input', title, initial, resolve })
    })
  }, [])

  const confirmAction = useCallback((title: string, message: string) => {
    return new Promise<boolean>((resolve) => {
      setModal({ kind: 'confirm', title, message, resolve })
    })
  }, [])

  const applyPalette = useCallback((p: Palette) => {
    setPalette(p)
    applyPaletteToCss(p)
  }, [])

  const openPrompt = useCallback(
    (kind: PromptKind, prev?: Mode) => {
      if (
        kind === 'command' ||
        kind === 'query' ||
        kind === 'gmode' ||
        kind === 'encoding' ||
        kind === 'line'
      ) {
        prevModeRef.current = prev ?? modeRef.current
      }
      updatePrompt({ kind, value: '' })
      const next: Mode =
        kind === 'command'
          ? 'command'
          : kind === 'query'
            ? 'query'
            : kind === 'gmode'
              ? 'gmode'
              : modeRef.current === 'insert'
                ? 'insert'
                : modeRef.current === 'visual'
                  ? 'visual'
                  : 'normal'
      applyMode(next)
    },
    [applyMode, updatePrompt],
  )

  // Clear error highlight after a few seconds (the message stays in the bar).
  useEffect(() => {
    if (!statusError) return undefined
    window.clearTimeout(errorTimerRef.current)
    errorTimerRef.current = window.setTimeout(() => setStatusError(false), 5000)
    return () => window.clearTimeout(errorTimerRef.current)
  }, [statusError, statusText])

  // Initial load: server info, theme, and saved session.
  useEffect(() => {
    let cancelled = false
    ;(async () => {
      try {
        const editorInfo = await api.info()
        const themeRes = await api.theme()
        let restoredTabs: EditorTab[] = []
        let restoredActive: string | null = null
        try {
          const session = await api.getSession()
          const sameRoot = !session.root || normPath(session.root) === normPath(editorInfo.root)
          if (sameRoot && Array.isArray(session.tabs) && session.tabs.length > 0) {
            for (const entry of session.tabs.slice(0, MAX_TABS)) {
              if (!entry || typeof entry.path !== 'string' || !entry.path) continue
              try {
                const data = await api.readFile(entry.path)
                const content = data.binary
                  ? `// Binary file (${data.size} bytes) cannot be edited in the web editor.\n`
                  : data.content
                restoredTabs.push({
                  path: data.path || entry.path,
                  name: baseName(data.path || entry.path),
                  content,
                  savedContent: content,
                  dirty: false,
                  language: languageForPath(data.path || entry.path),
                  encoding: data.encoding,
                  hash: data.hash,
                  mtime: data.mtime,
                  binary: data.binary,
                  eol: data.eol,
                  cursor: entry.cursor,
                  scrollTop: entry.scroll,
                })
              } catch {
                /* file may have been deleted since the session was saved */
              }
            }
            if (restoredTabs.length > 0) {
              const wanted = session.active
              restoredActive =
                restoredTabs.find((t) => t.path === wanted)?.path ?? restoredTabs[0].path
            }
          }
        } catch {
          /* no session stored yet */
        }
        if (cancelled) return
        const p = paletteFromTheme(themeRes.theme)
        setPalette(p)
        applyPaletteToCss(p)
        setThemes(themeRes.themes)
        setThemeName(themeRes.name)
        setInfo(editorInfo)
        setRoot(editorInfo.root)
        if (restoredTabs.length > 0) {
          setTabs(restoredTabs)
          setActivePath(restoredActive)
        }
        restoredRef.current = true
        setStatus(editorInfo.local_only ? 'Ready' : 'Read-only (non-loopback bind)')
        if (!editorInfo.local_only) setStatusError(false)
      } catch (e) {
        restoredRef.current = true
        setStatus(`Failed to load editor: ${(e as Error).message}`, true)
      }
    })()
    return () => {
      cancelled = true
    }
  }, [setStatus])

  // Persist session (tabs + cursors + active file) after changes settle.
  useEffect(() => {
    if (!restoredRef.current || !info) return undefined
    const timer = window.setTimeout(() => {
      const session: SessionData = {
        root: rootRef.current,
        tabs: tabsRef.current
          .filter((t) => t.path !== null)
          .map((t) => ({
            path: t.path as string,
            cursor: t.cursor,
            scroll: t.scrollTop,
          })),
        active: activeRef.current ?? undefined,
      }
      api.saveSession(session).catch(() => {
        /* read-only bind: session persistence is optional */
      })
    }, 700)
    return () => window.clearTimeout(timer)
  }, [tabs, activePath, root, info])

  // Git branch indicator for the status bar.
  useEffect(() => {
    if (!root) return undefined
    let cancelled = false
    const timer = window.setTimeout(() => {
      api
        .gitStatus()
        .then((st) => {
          if (!cancelled) setGitBranch(st.is_repo ? st.branch : '')
        })
        .catch(() => {
          if (!cancelled) setGitBranch('')
        })
    }, 120)
    return () => {
      cancelled = true
      window.clearTimeout(timer)
    }
  }, [refreshKey, root])

  // ── File operations ──────────────────────────────────────────────────

  const gotoLine = useCallback((line: number, col = 1) => {
    const ed = editorRef.current
    const model = ed?.getModel()
    if (!ed || !model) return
    const ln = Math.min(Math.max(1, Math.floor(line)), model.getLineCount())
    const maxCol = model.getLineMaxColumn(ln)
    ed.setPosition({ lineNumber: ln, column: Math.min(Math.max(1, col), maxCol) })
    ed.revealLineInCenter(ln)
    ed.focus()
  }, [])

  const openFile = useCallback(
    async (path: string, line?: number) => {
      const clean = path.replace(/\\/g, '/').replace(/^\/+/, '')
      const existing = tabsRef.current.find((t) => t.path === clean)
      if (existing) {
        if (line !== undefined && line > 0) {
          if (activeRef.current === clean) {
            gotoLine(line)
          } else {
            const next = tabsRef.current.map((t) =>
              t.path === clean ? { ...t, cursor: { line, column: 1 } } : t,
            )
            tabsRef.current = next
            setTabs(next)
          }
        }
        setActivePath(clean)
        setStatus(clean)
        return
      }
      if (tabsRef.current.length >= MAX_TABS) {
        setStatus(`Too many tabs (max ${MAX_TABS})`, true)
        return
      }
      try {
        const data = await api.readFile(clean)
        const content = data.binary
          ? `// Binary file (${data.size} bytes) cannot be edited in the web editor.\n`
          : data.content
        const tab: EditorTab = {
          path: data.path || clean,
          name: baseName(data.path || clean),
          content,
          savedContent: content,
          dirty: false,
          language: languageForPath(data.path || clean),
          encoding: data.encoding,
          hash: data.hash,
          mtime: data.mtime,
          binary: data.binary,
          eol: data.eol,
          cursor: line && line > 0 ? { line, column: 1 } : undefined,
        }
        const next = [...tabsRef.current, tab]
        tabsRef.current = next
        setTabs(next)
        setActivePath(tab.path)
        setStatus(`Opened ${tab.path}`)
      } catch (e) {
        setStatus(`Open failed: ${(e as Error).message}`, true)
      }
    },
    [gotoLine, setStatus],
  )

  const reloadTab = useCallback(
    async (path: string) => {
      try {
        const data = await api.readFile(path)
        const content = data.binary
          ? `// Binary file (${data.size} bytes) cannot be edited in the web editor.\n`
          : data.content
        setTabs((prev) =>
          prev.map((t) =>
            t.path === path
              ? {
                  ...t,
                  name: baseName(data.path || path),
                  content,
                  savedContent: content,
                  dirty: false,
                  encoding: data.encoding,
                  hash: data.hash,
                  mtime: data.mtime,
                  binary: data.binary,
                  eol: data.eol,
                }
              : t,
          ),
        )
        setRefreshKey((k) => k + 1)
        setStatus(`Reloaded ${path}`)
      } catch (e) {
        setStatus(`Reload failed: ${(e as Error).message}`, true)
      }
    },
    [setStatus],
  )

  const saveTab = useCallback(
    async (onlyPath?: string | null): Promise<boolean> => {
      const path = onlyPath === undefined ? activeRef.current : onlyPath
      const tab = tabsRef.current.find((t) => t.path === path)
      if (!tab) return false
      if (tab.path === null) {
        setStatus('Nothing to save in the welcome buffer')
        return false
      }
      if (tab.binary) {
        setStatus('Binary file cannot be saved in the text editor', true)
        return false
      }
      try {
        const res = await api.saveFile(
          tab.path,
          tab.content,
          tab.hash || undefined,
          tab.encoding || 'utf-8',
        )
        const snapshot = tab.content
        setTabs((prev) =>
          prev.map((t) =>
            t.path === tab.path
              ? {
                  ...t,
                  savedContent: snapshot,
                  dirty: t.content !== snapshot,
                  hash: res.hash,
                  mtime: res.mtime,
                  encoding: res.encoding,
                  eol: res.eol ?? t.eol,
                }
              : t,
          ),
        )
        setRefreshKey((k) => k + 1)
        setStatus(`Saved ${tab.path}`)
        return true
      } catch (e) {
        if (e instanceof ApiError && e.status === 409) {
          const ok = await confirmAction(
            'File changed on disk',
            `${tab.path}: ${e.message}. Reload from disk and discard your local changes?`,
          )
          if (ok) await reloadTab(tab.path)
          return false
        }
        setStatus(`Save failed: ${(e as Error).message}`, true)
        return false
      }
    },
    [confirmAction, reloadTab, setStatus],
  )

  const closeTab = useCallback(
    async (path: string | null, force = false): Promise<boolean> => {
      const list = tabsRef.current
      const idx = list.findIndex((t) => t.path === path)
      if (idx < 0) return false
      const tab = list[idx]
      if (tab.dirty && !force) {
        const ok = await confirmAction(
          'Unsaved changes',
          `"${tab.name}" has unsaved changes. Close anyway?`,
        )
        if (!ok) return false
      }
      const current = tabsRef.current
      const idxNow = current.findIndex((t) => t.path === path)
      if (idxNow < 0) return false
      const next = current.filter((t) => t.path !== path)
      tabsRef.current = next
      setTabs(next)
      if (activeRef.current === path) {
        const neighbor = next[Math.min(idxNow, next.length - 1)]
        activeRef.current = neighbor ? neighbor.path : null
        setActivePath(neighbor ? neighbor.path : null)
      }
      return true
    },
    [confirmAction],
  )

  const closeActive = useCallback(
    async (force = false): Promise<boolean> => {
      return closeTab(activeRef.current, force)
    },
    [closeTab],
  )

  const nextTab = useCallback((dir: number) => {
    const list = tabsRef.current
    if (list.length < 2) return
    const idx = list.findIndex((t) => t.path === activeRef.current)
    const next = list[(idx + dir + list.length) % list.length]
    if (next) {
      activeRef.current = next.path
      setActivePath(next.path)
    }
  }, [])

  const gotoFileStart = useCallback(() => {
    gotoLine(1, 1)
  }, [gotoLine])

  const gotoFileEnd = useCallback(() => {
    const ed = editorRef.current
    const model = ed?.getModel()
    if (!ed || !model) return
    const line = model.getLineCount()
    gotoLine(line, model.getLineMaxColumn(line))
  }, [gotoLine])

  const toggleHome = useCallback(() => {
    const ed = editorRef.current
    const model = ed?.getModel()
    const pos = ed?.getPosition()
    if (!ed || !model || !pos) return
    const text = model.getLineContent(pos.lineNumber)
    const indent = (text.match(/^\s*/)?.[0].length ?? 0) + 1
    const col = pos.column === indent && indent > 1 ? 1 : indent
    ed.setPosition({ lineNumber: pos.lineNumber, column: col })
    ed.focus()
  }, [])

  const pageMove = useCallback((dir: number) => {
    const ed = editorRef.current
    const model = ed?.getModel()
    const pos = ed?.getPosition()
    if (!ed || !model || !pos) return
    const visible = ed.getVisibleRanges()[0]
    const span = visible ? Math.max(1, visible.endLineNumber - visible.startLineNumber) : 20
    const line = Math.min(Math.max(1, pos.lineNumber + dir * span), model.getLineCount())
    ed.setPosition({ lineNumber: line, column: pos.column })
    ed.revealLineInCenterIfOutsideViewport(line)
    ed.focus()
  }, [])

  const panMove = useCallback((dir: number) => {
    const ed = editorRef.current
    if (!ed) return
    const left = Math.max(0, ed.getScrollLeft() + dir * 3 * 8)
    ed.setScrollLeft(left)
    ed.focus()
  }, [])

  const copySelectionOrLine = useCallback(() => {
    const ed = editorRef.current
    const model = ed?.getModel()
    const sel = ed?.getSelection()
    const pos = ed?.getPosition()
    if (!ed || !model || !sel || !pos) return
    const text = sel.isEmpty()
      ? model.getLineContent(pos.lineNumber)
      : model.getValueInRange(sel)
    yankRef.current = text
    yankLinewiseRef.current = sel.isEmpty()
    navigator.clipboard?.writeText(text).catch(() => {
      /* clipboard is optional */
    })
    setStatus(sel.isEmpty() ? `Copied line ${pos.lineNumber}` : 'Copied selection')
  }, [setStatus])

  const toggleExplorer = useCallback(() => {
    if (sidebarView === 'explorer' && sidebarVisible) {
      setSidebarVisible(false)
    } else {
      setSidebarView('explorer')
      setSidebarVisible(true)
    }
  }, [sidebarView, sidebarVisible])

  const toggleTerminal = useCallback(() => {
    if (bottomVisible && bottomView === 'terminal') {
      setBottomVisible(false)
      if (modeRef.current === 'term') applyMode('normal')
      return
    }
    setBottomView('terminal')
    setBottomVisible(true)
    applyMode('term')
    window.setTimeout(() => terminalRef.current?.focus(), 50)
  }, [applyMode, bottomView, bottomVisible])

  // Leave Term mode if the terminal panel is hidden or another panel is shown.
  useEffect(() => {
    if (mode === 'term' && (!bottomVisible || bottomView !== 'terminal')) {
      applyMode('normal')
    }
  }, [applyMode, bottomVisible, bottomView, mode])

  const openFileSearch = useCallback(() => {
    const ed = editorRef.current
    if (!ed) return
    ed.focus()
    ed.trigger('keyboard', 'actions.find', null)
  }, [])

  const quitFlow = useCallback(async (): Promise<boolean> => {
    const dirty = tabsRef.current.filter((t) => t.dirty)
    if (dirty.length > 0) {
      const ok = await confirmAction(
        'Quit with unsaved changes',
        `${dirty.length} tab(s) have unsaved changes. Quit anyway?`,
      )
      if (!ok) return false
    }
    setStatus('Quit — you can close this browser tab now')
    try {
      window.close()
    } catch {
      /* browsers block window.close for pages they did not open */
    }
    return true
  }, [confirmAction, setStatus])

  const createEntry = useCallback(
    async (name: string, isFile: boolean): Promise<boolean> => {
      const target = name.trim()
      if (!target) {
        setStatus('Usage: n <file> | m <dir> (names relative to sidebar root)', true)
        return false
      }
      try {
        await api.create(target, isFile ? 'template_simple' : 'dir')
        setRefreshKey((k) => k + 1)
        setStatus(isFile ? `Created file: ${target}` : `Created directory: ${target}`)
        if (isFile) await openFile(target)
        return true
      } catch (e) {
        setStatus((e as Error).message, true)
        return false
      }
    },
    [openFile, setStatus],
  )

  const applyEncoding = useCallback(
    async (encoding: string) => {
      const path = activeRef.current
      const tab = tabsRef.current.find((t) => t.path === path)
      if (!tab || !path) return
      try {
        const data = await api.readFile(path, encoding)
        const content = data.binary
          ? `// Binary file (${data.size} bytes) cannot be edited in the web editor.\n`
          : data.content
        setTabs((prev) =>
          prev.map((t) =>
            t.path === path
              ? {
                  ...t,
                  content,
                  savedContent: content,
                  dirty: false,
                  encoding: data.encoding,
                  hash: data.hash,
                  mtime: data.mtime,
                  binary: data.binary,
                  eol: data.eol,
                }
              : t,
          ),
        )
        setStatus(`Encoding: ${data.encoding}`)
      } catch (e) {
        setStatus(`Encoding failed: ${(e as Error).message}`, true)
      }
    },
    [setStatus],
  )

  const applyTheme = useCallback(
    async (name: string) => {
      try {
        const res = await api.setTheme(name)
        const p = paletteFromTheme(res.theme)
        applyPalette(p)
        setThemeName(res.name)
        setThemes(res.themes)
        setStatus(`Theme: ${res.name}`)
      } catch (e) {
        setStatus(`Theme failed: ${(e as Error).message}`, true)
      }
    },
    [applyPalette, setStatus],
  )

  const changeRoot = useCallback(
    async (path: string, pushHistory: boolean) => {
      try {
        const res = await api.cd(path)
        if (pushHistory && rootRef.current && normPath(rootRef.current) !== normPath(res.root)) {
          rootHistoryRef.current.push(rootRef.current)
        }
        setRoot(res.root)
        const w = welcomeTab()
        tabsRef.current = [w]
        setTabs([w])
        setActivePath(null)
        setRefreshKey((k) => k + 1)
        setStatus(`Workspace: ${res.root}`)
        window.setTimeout(() => editorRef.current?.focus(), 0)
      } catch (e) {
        setStatus(`cd: ${(e as Error).message}`, true)
      }
    },
    [setStatus],
  )

  const newFileInteractive = useCallback(
    async (kind: 'file' | 'dir') => {
      const name = await promptInput(
        kind === 'file' ? 'New file (relative to workspace root)' : 'New folder (relative to workspace root)',
        kind === 'file' ? 'untitled.txt' : 'new-folder',
      )
      if (!name) return
      const target = name.trim()
      if (!target) return
      try {
        await api.create(target, kind)
        setRefreshKey((k) => k + 1)
        setStatus(`Created ${target}`)
        if (kind === 'file') await openFile(target)
      } catch (e) {
        setStatus((e as Error).message, true)
      }
    },
    [openFile, promptInput, setStatus],
  )

  const execCommandLine = useCallback(
    async (command: string) => {
      try {
        const res = await api.exec(command)
        const code = res.code ?? -1
        pushOutput(`$ ${command}\n${res.output}${res.output && !res.output.endsWith('\n') ? '\n' : ''}[exit ${code}]`)
        setBottomVisible(true)
        setBottomView('output')
        setStatus(`Command exited with ${res.code ?? '?'}`, code !== 0)
      } catch (e) {
        const msg = (e as Error).message
        pushOutput(`$ ${command}\n[error] ${msg}`)
        setBottomVisible(true)
        setBottomView('output')
        setStatus(msg, true)
      }
    },
    [pushOutput, setStatus],
  )

  const runActiveFile = useCallback(async () => {
    const path = activeRef.current
    if (!path) {
      setStatus('No active file to run', true)
      return
    }
    const tab = tabsRef.current.find((t) => t.path === path)
    if (tab?.dirty) {
      const saved = await saveTab(path)
      if (!saved) return
    }
    try {
      const res = await api.run(path, true)
      const withCmd = res as unknown as { command?: string; output: string; code: number | null }
      const line = `$ ${withCmd.command ?? path}\n${withCmd.output}${withCmd.output && !withCmd.output.endsWith('\n') ? '\n' : ''}[exit ${withCmd.code ?? '?'}]`
      pushOutput(line)
      setBottomVisible(true)
      setBottomView('output')
      setStatus(`Run finished with ${withCmd.code ?? '?'}`, withCmd.code !== 0 && withCmd.code !== null)
    } catch (e) {
      const msg = (e as Error).message
      pushOutput(`[run error] ${msg}`)
      setStatus(msg, true)
    }
  }, [pushOutput, saveTab, setStatus])

  // ── Editing actions (Normal / Visual / Query modes) ───────────────────

  const deleteCurrentLine = useCallback(() => {
    const ed = editorRef.current
    const model = ed?.getModel()
    const pos = ed?.getPosition()
    if (!ed || !model || !pos) return
    const line = pos.lineNumber
    const lineCount = model.getLineCount()
    let range: monaco.Range
    if (line < lineCount) {
      range = new monaco.Range(line, 1, line + 1, 1)
    } else if (line > 1) {
      range = new monaco.Range(
        line - 1,
        model.getLineMaxColumn(line - 1),
        line,
        model.getLineMaxColumn(line),
      )
    } else {
      range = new monaco.Range(line, 1, line, model.getLineMaxColumn(line))
    }
    ed.executeEdits('ntc-delete-line', [{ range, text: '' }])
    const target = Math.min(line, Math.max(1, model.getLineCount()))
    ed.setPosition({ lineNumber: target, column: 1 })
    ed.focus()
  }, [])

  const deleteChar = useCallback(() => {
    const ed = editorRef.current
    const model = ed?.getModel()
    const pos = ed?.getPosition()
    if (!ed || !model || !pos) return
    const { lineNumber: line, column } = pos
    const maxCol = model.getLineMaxColumn(line)
    let range: monaco.Range | null = null
    if (column < maxCol) range = new monaco.Range(line, column, line, column + 1)
    else if (line < model.getLineCount()) range = new monaco.Range(line, column, line + 1, 1)
    if (!range) return
    ed.executeEdits('ntc-delete-char', [{ range, text: '' }])
    ed.setPosition(pos)
    ed.focus()
  }, [])

  const deleteSelection = useCallback(() => {
    const ed = editorRef.current
    const sel = ed?.getSelection()
    if (!ed || !sel || sel.isEmpty()) return false
    ed.executeEdits('ntc-delete-selection', [{ range: sel, text: '' }])
    ed.focus()
    return true
  }, [])

  const yankText = useCallback((text: string, linewise: boolean) => {
    yankRef.current = text
    yankLinewiseRef.current = linewise
    navigator.clipboard?.writeText(text).catch(() => {
      /* clipboard is optional */
    })
  }, [])

  const yankCurrentLine = useCallback(() => {
    const ed = editorRef.current
    const model = ed?.getModel()
    const pos = ed?.getPosition()
    if (!ed || !model || !pos) return
    const text = model.getLineContent(pos.lineNumber)
    yankText(text, true)
    setStatus(`Yanked line ${pos.lineNumber}`)
  }, [setStatus, yankText])

  const pasteRegister = useCallback(() => {
    const ed = editorRef.current
    const model = ed?.getModel()
    const pos = ed?.getPosition()
    if (!ed || !model || !pos) return
    const text = yankRef.current
    if (!text) {
      setStatus('Register is empty', true)
      return
    }
    if (yankLinewiseRef.current) {
      const line = pos.lineNumber
      const maxCol = model.getLineMaxColumn(line)
      ed.executeEdits('ntc-paste', [
        { range: new monaco.Range(line, maxCol, line, maxCol), text: `\n${text}` },
      ])
      ed.setPosition({ lineNumber: Math.min(line + 1, model.getLineCount()), column: 1 })
    } else {
      ed.executeEdits('ntc-paste', [{ range: new monaco.Range(pos.lineNumber, pos.column, pos.lineNumber, pos.column), text }])
      if (!text.includes('\n')) {
        ed.setPosition({ lineNumber: pos.lineNumber, column: pos.column + text.length })
      }
    }
    ed.focus()
  }, [setStatus])

  const moveWord = useCallback((kind: 'w' | 'b' | 'e') => {
    const ed = editorRef.current
    if (!ed) return
    const command =
      kind === 'w' ? 'cursorWordStartRight' : kind === 'b' ? 'cursorWordStartLeft' : 'cursorWordEndRight'
    ed.trigger('keyboard', command, null)
    ed.focus()
  }, [])

  const lineStart = useCallback(() => {
    const ed = editorRef.current
    const model = ed?.getModel()
    const pos = ed?.getPosition()
    if (!ed || !model || !pos) return
    ed.setPosition({ lineNumber: pos.lineNumber, column: 1 })
    ed.focus()
  }, [])

  const lineEnd = useCallback(() => {
    const ed = editorRef.current
    const model = ed?.getModel()
    const pos = ed?.getPosition()
    if (!ed || !model || !pos) return
    ed.setPosition({ lineNumber: pos.lineNumber, column: model.getLineMaxColumn(pos.lineNumber) })
    ed.focus()
  }, [])

  const firstNonBlank = useCallback(() => {
    const ed = editorRef.current
    const model = ed?.getModel()
    const pos = ed?.getPosition()
    if (!ed || !model || !pos) return
    const text = model.getLineContent(pos.lineNumber)
    const indent = text.match(/^\s*/)?.[0].length ?? 0
    ed.setPosition({ lineNumber: pos.lineNumber, column: indent + 1 })
    ed.focus()
  }, [])

  const openInsert = useCallback((kind: 'i' | 'a' | 'o' | 'O') => {
    const ed = editorRef.current
    const model = ed?.getModel()
    const pos = ed?.getPosition()
    if (!ed || !model || !pos) {
      applyMode('insert')
      return
    }
    const line = pos.lineNumber
    if (kind === 'a') {
      const maxCol = model.getLineMaxColumn(line)
      ed.setPosition({ lineNumber: line, column: Math.min(pos.column + 1, maxCol) })
    } else if (kind === 'o') {
      const maxCol = model.getLineMaxColumn(line)
      ed.executeEdits('ntc-open-line', [
        { range: new monaco.Range(line, maxCol, line, maxCol), text: '\n' },
      ])
      ed.setPosition({ lineNumber: line + 1, column: 1 })
    } else if (kind === 'O') {
      ed.executeEdits('ntc-open-line', [
        { range: new monaco.Range(line, 1, line, 1), text: '\n' },
      ])
      ed.setPosition({ lineNumber: line, column: 1 })
    }
    applyMode('insert')
    window.setTimeout(() => ed.focus(), 0)
  }, [applyMode])

  const replaceAll = useCallback(
    (oldText: string, newText: string) => {
      const ed = editorRef.current
      const model = ed?.getModel()
      if (!ed || !model || !oldText) return 0
      const current = model.getValue()
      if (!current.includes(oldText)) return 0
      const count = current.split(oldText).length - 1
      const lastLine = model.getLineCount()
      const range = new monaco.Range(1, 1, lastLine, model.getLineMaxColumn(lastLine))
      ed.executeEdits('ntc-replace-all', [
        { range, text: current.split(oldText).join(newText) },
      ])
      ed.focus()
      return count
    },
    [],
  )

  const transformSelection = useCallback((upper: boolean) => {
    const ed = editorRef.current
    const model = ed?.getModel()
    const sel = ed?.getSelection()
    if (!ed || !model || !sel) return
    const range = sel.isEmpty()
      ? new monaco.Range(sel.startLineNumber, 1, sel.startLineNumber, model.getLineMaxColumn(sel.startLineNumber))
      : sel
    const text = model.getValueInRange(range)
    ed.executeEdits('ntc-transform', [
      { range, text: upper ? text.toUpperCase() : text.toLowerCase() },
    ])
    ed.focus()
  }, [])

  const selectNext = useCallback(
    (word: string, all: boolean) => {
      const ed = editorRef.current
      const model = ed?.getModel()
      const pos = ed?.getPosition()
      if (!ed || !model || !pos || !word) return
      if (all) {
        const matches = model.findMatches(word, false, false, false, null, false, 1000)
        if (matches.length === 0) {
          setStatus(`No matches for ${word}`, true)
          return
        }
        ed.setSelections(
          matches.map((m) => ({
            selectionStartLineNumber: m.range.startLineNumber,
            selectionStartColumn: m.range.startColumn,
            positionLineNumber: m.range.endLineNumber,
            positionColumn: m.range.endColumn,
          })),
        )
        setStatus(`Selected ${matches.length} match(es)`)
        return
      }
      let match = model.findNextMatch(word, pos, false, false, null, false)
      if (!match) {
        match = model.findNextMatch(word, new monaco.Position(1, 1), false, false, null, false)
      }
      if (!match) {
        setStatus(`No matches for ${word}`, true)
        return
      }
      ed.setSelection(new monaco.Selection(match.range.startLineNumber, match.range.startColumn, match.range.endLineNumber, match.range.endColumn))
      ed.revealRangeInCenter(match.range)
      setStatus(`Match at ${match.range.startLineNumber}:${match.range.startColumn}`)
    },
    [setStatus],
  )

  const saveAliases = useCallback(() => {
    try {
      localStorage.setItem('ntc_editor_aliases', JSON.stringify(aliasesRef.current))
    } catch {
      /* storage may be disabled */
    }
  }, [])

  const executeQuery = useCallback(
    async (raw: string) => {
      const clearSelectionAndCursors = () => {
        const ed = editorRef.current
        const pos = ed?.getPosition()
        if (!ed || !pos) return
        ed.setSelection(
          new monaco.Selection(pos.lineNumber, pos.column, pos.lineNumber, pos.column),
        )
        ed.focus()
      }

      const lineRangeOfSelection = () => {
        const ed = editorRef.current
        const sel = ed?.getSelection()
        if (!ed || !sel) return null
        return { ed, sel }
      }

      const expandAlias = (template: string, argsStr: string): string => {
        const args = argsStr.split(/\s+/).filter(Boolean)
        let result = template
        for (let i = 0; i < args.length; i++) {
          result = result.split('${' + (i + 1) + '}').join(args[i])
        }
        const re = /\$\{([^}]*)\}/g
        return result.replace(re, (full, body: string) => {
          if (body.includes(':-')) {
            const [idxStr, ...def] = body.split(':-')
            const n = Number(idxStr)
            if (Number.isInteger(n) && n >= 1 && n <= args.length) return args[n - 1]
            if (Number.isInteger(n)) return def.join(':-')
            return full
          }
          const bracket = body.indexOf('[]')
          if (bracket >= 0) {
            const n = Number(body.slice(0, bracket))
            if (Number.isInteger(n) && n >= 1 && n <= args.length) return args.slice(n - 1).join(' ')
            return Number.isInteger(n) ? '' : full
          }
          const n = Number(body)
          if (Number.isInteger(n) && n >= 1 && n <= args.length) return args[n - 1]
          return full
        })
      }

      const runChain = async (input: string): Promise<void> => {
        const trimmed = input.trim()
        if (!trimmed) return
        for (const cmd of splitQueryChain(trimmed)) {
          const cont = await execOne(cmd)
          if (!cont) break
        }
      }

      const invokeAlias = async (stripped: string): Promise<void> => {
        const sp = stripped.indexOf(' ')
        const name = sp >= 0 ? stripped.slice(0, sp) : stripped
        const restArgs = sp >= 0 ? stripped.slice(sp + 1) : ''
        const stored = aliasesRef.current[name]
        if (stored !== undefined) {
          await runChain(expandAlias(stored, restArgs))
        } else {
          setStatus(`Unknown query: ${stripped}`, true)
        }
      }

      const selectNextMatch = (args: string) => {
        const ed = editorRef.current
        const model = ed?.getModel()
        const pos = ed?.getPosition()
        const sel = ed?.getSelection()
        if (!ed || !model || !pos || !sel) return
        let pat = unquoteArg(args)
        if (!pat) {
          const word = model.getWordAtPosition(pos)
          if (!word) {
            setStatus('/s <text> — select next occurrence', true)
            return
          }
          ed.setSelection(
            new monaco.Selection(
              pos.lineNumber,
              word.startColumn,
              pos.lineNumber,
              word.endColumn,
            ),
          )
          ed.focus()
          setStatus('Selected word')
          return
        }
        const from = sel.isEmpty() ? pos : sel.getEndPosition()
        let match = model.findNextMatch(pat, from, false, false, null, false)
        if (!match) match = model.findNextMatch(pat, new monaco.Position(1, 1), false, false, null, false)
        if (!match) {
          setStatus(`No matches for '${pat}'`, true)
          return
        }
        ed.setSelection(
          new monaco.Selection(
            match.range.startLineNumber,
            match.range.startColumn,
            match.range.endLineNumber,
            match.range.endColumn,
          ),
        )
        ed.revealRangeInCenter(match.range)
        ed.focus()
        setStatus(`Selected next '${pat}'`)
      }

      const selectAllOcc = (args: string) => {
        const ed = editorRef.current
        const model = ed?.getModel()
        if (!ed || !model) return
        const pat = unquoteArg(args)
        if (!pat) {
          setStatus('/sa "text" — select all occurrences', true)
          return
        }
        const matches = model.findMatches(pat, false, false, false, null, false, 5000)
        if (matches.length === 0) {
          setStatus(`No matches for '${pat}'`, true)
          return
        }
        ed.setSelections(
          matches.map(
            (m) =>
              new monaco.Selection(
                m.range.startLineNumber,
                m.range.startColumn,
                m.range.endLineNumber,
                m.range.endColumn,
              ),
          ),
        )
        ed.focus()
        setStatus(`Selected ${matches.length} occurrence(s) of '${pat}'`)
      }

      const gotoLineQuery = (args: string) => {
        const ed = editorRef.current
        const model = ed?.getModel()
        if (!ed || !model) return
        const tok = args.trim().split(/\s+/)[0] || ''
        const n = Number(tok)
        if (!tok || !Number.isInteger(n)) {
          setStatus('/l <line> — go to line', true)
          return
        }
        const line = Math.min(Math.max(1, n), model.getLineCount())
        ed.setSelection(new monaco.Selection(line, 1, line, 1))
        ed.revealLineInCenter(line)
        ed.focus()
        setStatus(`Selected line ${line}`)
      }

      const selectLinesNew = (args: string) => {
        const ed = editorRef.current
        const model = ed?.getModel()
        if (!ed || !model) return
        const usage = '/sl <line> | A B | A , B , …'
        const tokens = args.replace(/,/g, ' , ').split(/\s+/).filter(Boolean)
        if (tokens.length === 0) {
          setStatus(usage, true)
          return
        }
        const hasComma = tokens.includes(',')
        const rawNums = tokens.filter((t) => t !== ',')
        if (rawNums.some((t) => !Number.isInteger(Number(t)) || Number(t) <= 0)) {
          setStatus(usage, true)
          return
        }
        const lineCount = model.getLineCount()
        const clamp = (n: number) => Math.min(Math.max(1, n), lineCount)
        const nums = rawNums.map((t) => clamp(Number(t)))
        if (hasComma) {
          const ys = Array.from(new Set(nums)).sort((a, b) => a - b)
          ed.setSelections(
            ys.map(
              (y) =>
                new monaco.Selection(y, 1, y, model.getLineMaxColumn(y)),
            ),
          )
          ed.focus()
          setStatus(`Selected ${ys.length} line(s)`)
          return
        }
        if (nums.length === 1) {
          const y = nums[0]
          ed.setSelection(new monaco.Selection(y, 1, y, model.getLineMaxColumn(y)))
          ed.focus()
          setStatus(`Selected line ${y}`)
        } else if (nums.length === 2) {
          const a = Math.min(nums[0], nums[1])
          const b = Math.max(nums[0], nums[1])
          ed.setSelection(new monaco.Selection(a, 1, b, model.getLineMaxColumn(b)))
          ed.focus()
          setStatus(`Selected lines ${a}-${b}`)
        } else {
          setStatus(usage, true)
        }
      }

      const replaceInSelection = (args: string) => {
        const ed = editorRef.current
        const model = ed?.getModel()
        const sel = ed?.getSelection()
        if (!ed || !model || !sel) return
        const parts = splitQuotedArgs(args)
        if (parts.length !== 2) {
          setStatus('/rp <find> <replace> (quote multi-word)', true)
          return
        }
        const [find, replace] = parts
        if (!find) {
          setStatus('Find pattern is empty', true)
          return
        }
        if (sel.isEmpty()) {
          setStatus('Select text first for /rp', true)
          return
        }
        const selText = model.getValueInRange(sel)
        const re = new RegExp(find.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'gi')
        let count = 0
        const replaced = selText.replace(re, () => {
          count += 1
          return replace
        })
        if (count > 0) {
          ed.executeEdits('ntc-query-rp', [{ range: sel, text: replaced }])
          ed.focus()
        }
        setStatus(`Replaced ${count} occurrence(s)`)
      }

      const addText = (args: string) => {
        const ed = editorRef.current
        const model = ed?.getModel()
        const sel = ed?.getSelection()
        if (!ed || !model || !sel) return
        const raw = args.trim()
        if (!raw) {
          setStatus('Usage: /add <text> to #end|#start|#hm', true)
          return
        }
        const pos = raw.lastIndexOf(' to ')
        if (pos < 0) {
          setStatus('Format: /add <text> to #end|#start|#hm', true)
          return
        }
        const text = raw.slice(0, pos)
        const target = raw.slice(pos + 4).trim().toLowerCase()
        if (!text || !target) {
          setStatus('Format: /add <text> to #end|#start|#hm', true)
          return
        }
        const isEnd = target === '#end'
        const isStart = target === '#start' || target === '#hm'
        if (!isEnd && !isStart) {
          setStatus('/add target must be #end, #start or #hm', true)
          return
        }
        if (sel.isEmpty()) {
          setStatus('Select lines first for /add', true)
          return
        }
        const edits: Array<{ range: monaco.Range; text: string }> = []
        for (let li = sel.startLineNumber; li <= sel.endLineNumber; li++) {
          const col = isEnd ? model.getLineMaxColumn(li) : 1
          edits.push({ range: new monaco.Range(li, col, li, col), text })
        }
        ed.executeEdits('ntc-query-add', edits)
        ed.focus()
        setStatus(`Added text to ${sel.endLineNumber - sel.startLineNumber + 1} line(s)`)
      }

      const removeText = (args: string) => {
        const ed = editorRef.current
        const model = ed?.getModel()
        const sel = ed?.getSelection()
        if (!ed || !model || !sel) return
        const raw = args.trim()
        if (!raw) {
          setStatus('Usage: /rm <text> from #end|#start|#hm', true)
          return
        }
        const pos = raw.lastIndexOf(' from ')
        if (pos < 0) {
          setStatus('Format: /rm <text> from #end|#start|#hm', true)
          return
        }
        const text = raw.slice(0, pos)
        const target = raw.slice(pos + 6).trim().toLowerCase()
        if (!text || !target) {
          setStatus('Format: /rm <text> from #end|#start|#hm', true)
          return
        }
        const isEnd = target === '#end'
        const isStart = target === '#start' || target === '#hm'
        if (!isEnd && !isStart) {
          setStatus('/rm target must be #end, #start or #hm', true)
          return
        }
        if (sel.isEmpty()) {
          setStatus('Select lines first for /rm', true)
          return
        }
        const edits: Array<{ range: monaco.Range; text: string }> = []
        let removed = 0
        let total = 0
        for (let li = sel.startLineNumber; li <= sel.endLineNumber; li++) {
          total += 1
          const line = model.getLineContent(li)
          let next: string | null = null
          if (isEnd && line.endsWith(text)) next = line.slice(0, line.length - text.length)
          else if (isStart && line.startsWith(text)) next = line.slice(text.length)
          if (next !== null) {
            removed += 1
            edits.push({
              range: new monaco.Range(li, 1, li, model.getLineMaxColumn(li)),
              text: next,
            })
          }
        }
        if (edits.length > 0) {
          ed.executeEdits('ntc-query-rm', edits)
          ed.focus()
        }
        setStatus(`Removed from ${removed} line(s), skipped ${total - removed}`)
      }

      const setAlign = (args: string) => {
        const ed = editorRef.current
        const model = ed?.getModel()
        const sel = ed?.getSelection()
        if (!ed || !model || !sel) return
        const raw = args.trim()
        if (!raw) {
          setStatus('Usage: /set <pattern> to #end|#start|#hm', true)
          return
        }
        const pos = raw.lastIndexOf(' to ')
        if (pos < 0) {
          setStatus('Format: /set <pattern> to #end|#start|#hm', true)
          return
        }
        const pattern = raw.slice(0, pos)
        const target = raw.slice(pos + 4).trim().toLowerCase()
        if (!pattern || !target) {
          setStatus('Format: /set <pattern> to #end|#start|#hm', true)
          return
        }
        const isEnd = target === '#end'
        const isStart = target === '#start' || target === '#hm'
        if (!isEnd && !isStart) {
          setStatus('/set target must be #end, #start or #hm', true)
          return
        }
        if (sel.isEmpty()) {
          setStatus('Select lines first for /set', true)
          return
        }
        const matches: Array<{ li: number; offset: number }> = []
        const patLower = pattern.toLowerCase()
        for (let li = sel.startLineNumber; li <= sel.endLineNumber; li++) {
          const offset = model.getLineContent(li).toLowerCase().indexOf(patLower)
          if (offset >= 0) matches.push({ li, offset })
        }
        if (matches.length === 0) {
          setStatus(`No lines match '${pattern}'`, true)
          return
        }
        const edits: Array<{ range: monaco.Range; text: string }> = []
        if (isEnd) {
          const maxPos = Math.max(...matches.map((m) => m.offset))
          for (const { li, offset } of matches) {
            if (offset < maxPos) {
              edits.push({
                range: new monaco.Range(li, offset + 1, li, offset + 1),
                text: ' '.repeat(maxPos - offset),
              })
            }
          }
        } else {
          const minPos = Math.min(...matches.map((m) => m.offset))
          for (const { li, offset } of matches) {
            if (offset > minPos) {
              const excess = offset - minPos
              edits.push({ range: new monaco.Range(li, 1, li, excess + 1), text: '' })
            }
          }
        }
        if (edits.length > 0) {
          ed.executeEdits('ntc-query-set', edits)
          ed.focus()
        }
        setStatus(`Aligned ${matches.length} line(s)`)
      }

      const addCursors = (args: string) => {
        const ed = editorRef.current
        const model = ed?.getModel()
        const sel = ed?.getSelection()
        if (!ed || !model || !sel) return
        const opt = (args.trim().split(/\s+/)[0] || '#hm').toLowerCase()
        if (!['#hm', '#end', '#start'].includes(opt)) {
          setStatus('/z [#hm|#end|#start] (default #hm)', true)
          return
        }
        if (sel.isEmpty()) {
          setStatus('Select lines first for /z', true)
          return
        }
        const selections: monaco.Selection[] = []
        for (let li = sel.startLineNumber; li <= sel.endLineNumber; li++) {
          const col =
            opt === '#end'
              ? model.getLineMaxColumn(li)
              : Math.max(1, model.getLineFirstNonWhitespaceColumn(li) || 1)
          selections.push(new monaco.Selection(li, col, li, col))
        }
        ed.setSelections(selections)
        updatePrompt(null)
        applyMode('insert')
        ed.focus()
        setStatus(`Added ${selections.length} cursor(s)`)
      }

      const runQal = async (args: string): Promise<void> => {
        const raw = args.trim()
        const sp = raw.indexOf(' ')
        const sub = sp >= 0 ? raw.slice(0, sp) : raw
        const subargs = sp >= 0 ? raw.slice(sp + 1).trim() : ''
        const [name, ...restName] = subargs.split(/\s+/)
        const query = restName.join(' ').trim()
        switch (sub) {
          case 'add': {
            if (!name || !query) {
              setStatus('/qal add <name> <query>', true)
              return
            }
            if (isReservedQueryVerb(name)) {
              setStatus(`'${name}' is a reserved query verb`, true)
              return
            }
            if (aliasesRef.current[name] !== undefined) {
              setStatus(`Alias '${name}' already exists`, true)
              return
            }
            aliasesRef.current[name] = query
            saveAliases()
            setStatus(`Alias '${name}' added`)
            return
          }
          case 'rm':
          case 'remove': {
            if (!name) {
              setStatus('/qal rm <name>', true)
              return
            }
            if (aliasesRef.current[name] !== undefined) {
              delete aliasesRef.current[name]
              saveAliases()
              setStatus(`Alias '${name}' removed`)
            } else {
              setStatus(`Alias '${name}' not found`, true)
            }
            return
          }
          case 'info': {
            if (!name) {
              setStatus('/qal info <name>', true)
              return
            }
            const stored = aliasesRef.current[name]
            if (stored === undefined) setStatus(`Alias '${name}' not found`, true)
            else setStatus(`'${name}' -> ${stored}`)
            return
          }
          case 'edit': {
            if (!name || !query) {
              setStatus('/qal edit <name> <query>', true)
              return
            }
            if (aliasesRef.current[name] === undefined) {
              setStatus(`Alias '${name}' not found`, true)
              return
            }
            aliasesRef.current[name] = query
            saveAliases()
            setStatus(`Alias '${name}' updated`)
            return
          }
          case 'rnm':
          case 'rename': {
            const m = subargs.match(/^(\S+)\s+to\s+(\S+)$/)
            if (!m) {
              setStatus('/qal rnm <old> to <new>', true)
              return
            }
            const [, oldName, newName] = m
            if (isReservedQueryVerb(newName)) {
              setStatus(`'${newName}' is a reserved query verb`, true)
              return
            }
            if (aliasesRef.current[newName] !== undefined) {
              setStatus(`Alias '${newName}' already exists`, true)
              return
            }
            const stored = aliasesRef.current[oldName]
            if (stored === undefined) {
              setStatus(`Alias '${oldName}' not found`, true)
              return
            }
            delete aliasesRef.current[oldName]
            aliasesRef.current[newName] = stored
            saveAliases()
            setStatus(`Renamed alias '${oldName}' to '${newName}'`)
            return
          }
          case 'list':
          case 'ls': {
            const names = Object.keys(aliasesRef.current).sort()
            if (names.length === 0) setStatus('No aliases saved')
            else setStatus(`Aliases: ${names.map((n) => `${n} -> ${aliasesRef.current[n]}`).join(' | ')}`)
            return
          }
          case 'run': {
            await invokeAlias(subargs)
            return
          }
          default:
            setStatus('/qal add|rm|info|edit|rnm|list|run')
        }
      }

      const execOne = async (cmd: string): Promise<boolean> => {
        const stripped = cmd.startsWith('/') ? cmd.slice(1) : cmd
        const sp = stripped.indexOf(' ')
        const verb = sp >= 0 ? stripped.slice(0, sp) : stripped
        const args = sp >= 0 ? stripped.slice(sp + 1).trim() : ''
        switch (verb) {
          case 's':
            selectNextMatch(args)
            return true
          case 'l':
            gotoLineQuery(args)
            return true
          case 'sa':
            selectAllOcc(args)
            return true
          case 'sal': {
            const ed = editorRef.current
            const model = ed?.getModel()
            if (ed && model) {
              const last = model.getLineCount()
              ed.setSelection(new monaco.Selection(1, 1, last, model.getLineMaxColumn(last)))
              ed.focus()
              setStatus('Selected all lines')
            }
            return true
          }
          case 'sl':
            selectLinesNew(args)
            return true
          case 'rp':
            replaceInSelection(args)
            return true
          case 'c':
          case 'cs':
            clearSelectionAndCursors()
            setStatus('Selection cleared')
            return true
          case 'qal':
            await runQal(args)
            return true
          case 'exit':
          case 'quit':
            returnToPrevMode()
            return false
          case 'help':
            updatePrompt(null)
            applyMode('normal')
            setSidebarView('help')
            setSidebarVisible(true)
            return false
          case 'undo':
            editorRef.current?.trigger('keyboard', 'undo', null)
            return true
          case 'redo':
            editorRef.current?.trigger('keyboard', 'redo', null)
            return true
          case 'upper':
          case 'up':
          case 'lower':
          case 'low': {
            const ed = editorRef.current
            const sel = ed?.getSelection()
            if (!ed || !sel || sel.isEmpty()) {
              setStatus('Select text first for case change', true)
              return true
            }
            transformSelection(verb === 'upper' || verb === 'up')
            setStatus(verb === 'upper' || verb === 'up' ? 'UPPERCASE' : 'lowercase')
            return true
          }
          case 'z':
            addCursors(args)
            return true
          case 'add':
            addText(args)
            return true
          case 'rm':
            removeText(args)
            return true
          case 'set':
            setAlign(args)
            return true
          default:
            if (isReservedQueryVerb(verb)) {
              setStatus(`Unknown query: ${stripped}`, true)
              return true
            }
            await invokeAlias(stripped)
            return true
        }
      }

      await runChain(raw)
    },
    [applyMode, returnToPrevMode, saveAliases, setStatus, transformSelection, updatePrompt],
  )

  const executeGmode = useCallback(
    async (cmd: string): Promise<GmodeResult> => {
      const tabMatch = cmd.match(/^([tT])(\d*)$/)
      if (tabMatch) {
        const back = tabMatch[1] === 'T'
        const n = tabMatch[2] ? Number(tabMatch[2]) : 0
        if (n === 0) {
          nextTab(back ? -1 : 1)
          return 'normal'
        }
        if (n < 1 || n > tabsRef.current.length) {
          setStatus(`No tab ${n} (1-${tabsRef.current.length})`, true)
          return 'stay'
        }
        const target = tabsRef.current[n - 1]
        if (target) {
          activeRef.current = target.path
          setActivePath(target.path)
        }
        return 'normal'
      }
      if (cmd === 'qt') {
        const closed = await closeActive(false)
        if (closed && tabsRef.current.length === 0) {
          const quitting = await quitFlow()
          return quitting ? 'exit' : 'normal'
        }
        return 'normal'
      }
      if (cmd === 'aqt') {
        const paths = tabsRef.current.map((t) => t.path)
        for (const p of paths) {
          await closeTab(p, false)
        }
        return 'normal'
      }
      if (cmd === 'q') {
        const quitting = await quitFlow()
        return quitting ? 'exit' : 'normal'
      }
      if (cmd === 'u') {
        editorRef.current?.trigger('keyboard', 'undo', null)
        return 'normal'
      }
      if (cmd === 'r') {
        editorRef.current?.trigger('keyboard', 'redo', null)
        return 'normal'
      }
      if (cmd === 'i') {
        return 'insert'
      }
      if (cmd === 'v') {
        return 'visual'
      }
      if (cmd === 'e') {
        setSidebarView('explorer')
        setSidebarVisible(true)
        return 'normal'
      }
      if (cmd === 'n' || cmd.startsWith('n ')) {
        const name = cmd.slice(1).trim()
        if (!name) {
          setStatus('Usage: n <file> | m <dir> (names relative to sidebar root)', true)
          return 'stay'
        }
        const ok = await createEntry(name, true)
        return ok ? 'normal' : 'stay'
      }
      if (cmd === 'm' || cmd.startsWith('m ')) {
        const name = cmd.slice(1).trim()
        if (!name) {
          setStatus('Usage: n <file> | m <dir> (names relative to sidebar root)', true)
          return 'stay'
        }
        const ok = await createEntry(name, false)
        return ok ? 'normal' : 'stay'
      }
      if (/^\d+$/.test(cmd)) {
        const model = editorRef.current?.getModel()
        const n = Number(cmd)
        if (!model) return 'normal'
        const total = model.getLineCount()
        if (n < 1 || n > total) {
          setStatus(`Line ${n} out of range (1-${total})`, true)
          return 'stay'
        }
        gotoLine(n, 1)
        return 'normal'
      }
      setStatus(`Unknown gmode command: '${cmd}'`, true)
      return 'stay'
    },
    [applyMode, closeActive, closeTab, createEntry, gotoLine, nextTab, quitFlow, setStatus],
  )

  const executeCommand = useCallback(
    async (raw: string) => {
      const input = raw.trim()
      if (!input) return
      if (input.startsWith('!')) {
        await execCommandLine(input.slice(1).trim())
        return
      }
      if (/^\d+$/.test(input) || input.startsWith('l ') || input.startsWith('line ')) {
        const n = Number(input.replace(/^(l|line)\s+/, '').trim())
        if (Number.isInteger(n)) gotoLine(n)
        else setStatus('Usage: :<line> or :l <line>', true)
        return
      }
      const tokens = tokenizeLine(input)
      if (tokens.length === 0) return
      const name = tokens[0]
      const rest = tokens.slice(1)
      const joined = rest.join(' ')
      switch (name) {
        case 'w': {
          const ok = await saveTab()
          if (!ok) return
          return
        }
        case 'wq': {
          const path = activeRef.current
          const ok = await saveTab()
          if (!ok) return
          await closeTab(path)
          return
        }
        case 'q':
          await closeActive(false)
          return
        case 'q!':
          await closeActive(true)
          return
        case 'e':
        case 'e!':
          if (activeRef.current) await reloadTab(activeRef.current)
          return
        case 'ne': {
          let kind: 'file' | 'template_simple' | 'template_super' = 'file'
          let target = ''
          for (const arg of rest) {
            if (arg === '--init') kind = 'template_simple'
            else if (arg === '--super') kind = 'template_super'
            else target = arg
          }
          if (!target) {
            const answer = await promptInput('New file', kind === 'file' ? 'untitled.txt' : 'demo.py')
            if (!answer) return
            target = answer.trim()
          }
          if (!target) return
          try {
            await api.create(target, kind)
            setRefreshKey((k) => k + 1)
            setStatus(`Created ${target}`)
            await openFile(target)
          } catch (e) {
            setStatus((e as Error).message, true)
          }
          return
        }
        case 'touch':
        case 'mkf': {
          const target = joined || (await promptInput('Create file', 'untitled.txt')) || ''
          if (!target.trim()) return
          try {
            await api.create(target.trim(), 'file')
            setRefreshKey((k) => k + 1)
            setStatus(`Created ${target.trim()}`)
            await openFile(target.trim())
          } catch (e) {
            setStatus((e as Error).message, true)
          }
          return
        }
        case 'mkdir':
        case 'mkd': {
          const target = joined || (await promptInput('Create folder', 'new-folder')) || ''
          if (!target.trim()) return
          try {
            await api.create(target.trim(), 'dir')
            setRefreshKey((k) => k + 1)
            setStatus(`Created folder ${target.trim()}`)
          } catch (e) {
            setStatus((e as Error).message, true)
          }
          return
        }
        case 'rmf':
        case 'rmd': {
          const target = joined.trim()
          if (!target) {
            setStatus(`Usage: :${name} <path>`, true)
            return
          }
          const ok = await confirmAction(
            name === 'rmf' ? 'Delete file' : 'Delete folder',
            `Delete ${target}?${name === 'rmd' ? ' This removes it recursively.' : ''}`,
          )
          if (!ok) return
          try {
            await api.remove(target)
            const prefix = target.replace(/\/+$/, '')
            const doomed = tabsRef.current.filter(
              (t) => t.path === prefix || (t.path && t.path.startsWith(`${prefix}/`)),
            )
            for (const t of doomed) await closeTab(t.path, true)
            setRefreshKey((k) => k + 1)
            setStatus(`Deleted ${target}`)
          } catch (e) {
            setStatus((e as Error).message, true)
          }
          return
        }
        case 'cd': {
          let target = joined.trim()
          if (!target) {
            const answer = await promptInput('Change workspace root', rootRef.current)
            if (!answer) return
            target = answer.trim()
          }
          if (!target) return
          await changeRoot(target, true)
          return
        }
        case 'back': {
          const prev = rootHistoryRef.current.pop()
          if (!prev) {
            setStatus('No previous workspace root', true)
            return
          }
          await changeRoot(prev, false)
          return
        }
        case 'gosc': {
          try {
            const res = await api.gosc(joined)
            if (res.matches.length === 0) {
              setStatus('gosc: no directories matched', true)
              return
            }
            if (res.matches.length === 1) {
              await changeRoot(res.matches[0], true)
            } else {
              setStatus(`gosc: ${res.matches.slice(0, 6).join(' · ')}`)
            }
          } catch (e) {
            setStatus((e as Error).message, true)
          }
          return
        }
        case 'gs':
        case 'search':
          setSidebarView('search')
          setSidebarVisible(true)
          setStatus('Search panel opened')
          return
        case 'theme': {
          if (!joined.trim()) {
            setSidebarView('theme')
            setSidebarVisible(true)
            return
          }
          await applyTheme(joined.trim())
          return
        }
        case 'git': {
          const sub = rest[0]
          if (sub !== 'diff' && sub !== 'blame') {
            setSidebarView('git')
            setSidebarVisible(true)
            return
          }
          const path = activeRef.current
          if (!path) {
            setStatus('No active file', true)
            return
          }
          try {
            if (sub === 'diff') {
              const res = await api.gitDiff(path)
              pushOutput(`$ git diff -- ${res.path}\n${res.diff || '(no diff)'}`)
            } else {
              const res = await api.gitBlame(path)
              pushOutput(`$ git blame -- ${path}\n${res.raw || '(no blame data)'}`)
            }
            setBottomVisible(true)
            setBottomView('output')
            setStatus(`git ${sub}: ${path}`)
          } catch (e) {
            setStatus((e as Error).message, true)
          }
          return
        }
        case 'tp':
          setStatus('Teleport is terminal-only here — run `tp` in the terminal panel', true)
          return
        case 'auto':
          setStatus('Auto-save-on-exit is a TUI editor option; use Ctrl+S here')
          return
        case 'syntax':
          setStatus('Syntax highlighting follows the file language (Monaco)')
          return
        case 'lsp':
          setStatus('Completion and hover use the ntc language service')
          return
        case 'run':
          await runActiveFile()
          return
        case 'help':
        case '?':
          setSidebarView('help')
          setSidebarVisible(true)
          setStatus('Help panel opened')
          return
        case 'u':
        case 'undo':
          editorRef.current?.trigger('keyboard', 'undo', null)
          return
        case 'r':
        case 'redo':
          editorRef.current?.trigger('keyboard', 'redo', null)
          return
        case 'x':
          openPrompt('query', 'normal')
          return
        case 'i':
          applyMode('insert')
          setStatus('INSERT')
          window.setTimeout(() => editorRef.current?.focus(), 0)
          return
        case 'v':
          applyMode('visual')
          setStatus('VISUAL')
          return
        case 'h':
          setSidebarView('help')
          setSidebarVisible(true)
          return
        case 'f':
          openFileSearch()
          return
        case 'qal': {
          if (rest.length < 2) {
            const names = Object.keys(aliasesRef.current)
            setStatus(names.length ? `Aliases: ${names.join(', ')}` : 'No aliases saved')
            return
          }
          aliasesRef.current[rest[0]] = rest.slice(1).join(' ')
          saveAliases()
          setStatus(`Alias saved: ${rest[0]}`)
          return
        }
        default: {
          const alias = aliasesRef.current[name]
          if (alias) {
            const expanded = joined ? `${alias} ${joined}` : alias
            await executeCommand(expanded)
            return
          }
          setStatus(`Unknown command: :${name}`, true)
        }
      }
    },
    [
      applyMode,
      applyTheme,
      changeRoot,
      closeActive,
      closeTab,
      confirmAction,
      execCommandLine,
      gotoLine,
      openFile,
      openFileSearch,
      openPrompt,
      promptInput,
      pushOutput,
      reloadTab,
      runActiveFile,
      saveAliases,
      saveTab,
      setStatus,
    ],
  )

  const focusAfterPrompt = useCallback(() => {
    window.setTimeout(() => {
      if (promptRef.current) promptInputRef.current?.focus()
      else editorRef.current?.focus()
    }, 0)
  }, [])

  const cancelPrompt = useCallback(() => {
    const current = promptRef.current
    if (!current) return
    if (
      current.kind === 'gmode' ||
      current.kind === 'query' ||
      current.kind === 'encoding' ||
      current.kind === 'line'
    ) {
      returnToPrevMode()
      return
    }
    updatePrompt(null)
    applyMode('normal')
    focusAfterPrompt()
  }, [applyMode, focusAfterPrompt, returnToPrevMode, updatePrompt])

  const submitPrompt = useCallback(
    async (value: string) => {
      const current = promptRef.current
      if (!current) return
      const text = value.trim()
      if (current.kind === 'line') {
        updatePrompt(null)
        applyMode('normal')
        const n = Number(text)
        if (Number.isFinite(n)) gotoLine(n)
        focusAfterPrompt()
        return
      }
      if (current.kind === 'create-file' || current.kind === 'create-dir') {
        updatePrompt(null)
        applyMode('normal')
        if (text) await createEntry(text, current.kind === 'create-file')
        focusAfterPrompt()
        return
      }
      if (current.kind === 'encoding') {
        updatePrompt(null)
        applyMode('normal')
        const enc = text || ENCODINGS[0]
        if (!ENCODINGS.some((e) => e.toLowerCase() === enc.toLowerCase())) {
          setStatus(`Unknown encoding: ${enc}`, true)
        } else {
          await applyEncoding(enc)
        }
        focusAfterPrompt()
        return
      }
      if (current.kind === 'command') {
        updatePrompt(null)
        applyMode('normal')
        await executeCommand(text)
        focusAfterPrompt()
        return
      }
      if (current.kind === 'query') {
        updatePrompt({ kind: 'query', value: '' })
        if (text) await executeQuery(text)
        if (promptRef.current?.kind === 'query') focusAfterPrompt()
        return
      }
      if (current.kind === 'gmode') {
        if (value === '') {
          returnToPrevMode()
          return
        }
        const result = await executeGmode(value)
        if (result === 'stay') {
          updatePrompt({ kind: 'gmode', value: '' })
          applyMode('gmode')
          focusAfterPrompt()
          return
        }
        updatePrompt(null)
        if (result === 'insert') {
          applyMode('insert')
          setStatus('INSERT')
        } else if (result === 'visual') {
          applyMode('visual')
          setStatus('VISUAL')
        } else {
          applyMode('normal')
        }
        focusAfterPrompt()
      }
    },
    [
      applyEncoding,
      applyMode,
      createEntry,
      executeCommand,
      executeGmode,
      executeQuery,
      focusAfterPrompt,
      gotoLine,
      returnToPrevMode,
      setStatus,
      updatePrompt,
    ],
  )

  const showSidebar = useCallback((view: SidebarView) => {
    setSidebarView(view)
    setSidebarVisible(true)
  }, [])

  // Global mode key handling. Normal / Visual / Gmode / Query / Command follow
  // the TUI key maps. Insert is left to Monaco plus the TUI shortcuts the
  // browser lets us intercept.
  useEffect(() => {
    const clearVisualMarks = () => {
      const ed = editorRef.current
      if (ed && visualMarksRef.current.length > 0) {
        ed.deltaDecorations(visualMarksRef.current, [])
        visualMarksRef.current = []
      }
    }
    const collapseSelection = () => {
      const ed = editorRef.current
      const sel = ed?.getSelection()
      if (ed && sel && !sel.isEmpty()) {
        const p = sel.getPosition()
        ed.setSelection(new monaco.Selection(p.lineNumber, p.column, p.lineNumber, p.column))
      }
    }
    const extendPage = (dir: number) => {
      const ed = editorRef.current
      const model = ed?.getModel()
      const sel = ed?.getSelection()
      if (!ed || !model || !sel) return
      const visible = ed.getVisibleRanges()[0]
      const span = visible ? Math.max(1, visible.endLineNumber - visible.startLineNumber) : 20
      const anchorLine = sel.selectionStartLineNumber
      const anchorCol = sel.selectionStartColumn
      const targetLine = Math.min(
        Math.max(1, sel.positionLineNumber + dir * span),
        model.getLineCount(),
      )
      const targetCol = Math.min(sel.positionColumn, model.getLineMaxColumn(targetLine))
      ed.setSelection(new monaco.Selection(anchorLine, anchorCol, targetLine, targetCol))
      ed.revealLineInCenterIfOutsideViewport(targetLine)
      ed.focus()
    }
    const visualNextOccurrence = () => {
      const ed = editorRef.current
      const model = ed?.getModel()
      const sel = ed?.getSelection()
      if (!ed || !model || !sel || sel.isEmpty()) return
      const text = model.getValueInRange(sel)
      if (!text || text.includes('\n')) return
      const deco = ed.deltaDecorations(
        [],
        [{ range: sel, options: { inlineClassName: 'ntc-visual-mark' } }],
      )
      visualMarksRef.current.push(...deco)
      let match = model.findNextMatch(text, sel.getEndPosition(), false, false, null, false)
      if (!match) {
        match = model.findNextMatch(text, new monaco.Position(1, 1), false, false, null, false)
      }
      if (!match) {
        setStatus(`No matches for '${text}'`, true)
        return
      }
      ed.setSelection(
        new monaco.Selection(
          match.range.startLineNumber,
          match.range.startColumn,
          match.range.endLineNumber,
          match.range.endColumn,
        ),
      )
      ed.revealRangeInCenter(match.range)
      ed.focus()
    }
    const visualInsertSpace = () => {
      const ed = editorRef.current
      const sel = ed?.getSelection()
      if (!ed || !sel) return
      const start = sel.getStartPosition()
      ed.executeEdits('ntc-visual-space', [
        {
          range: new monaco.Range(start.lineNumber, start.column, start.lineNumber, start.column),
          text: ' ',
        },
      ])
      ed.focus()
    }
    const visualBackspaceSpace = () => {
      const ed = editorRef.current
      const model = ed?.getModel()
      const sel = ed?.getSelection()
      if (!ed || !model || !sel) return
      const start = sel.getStartPosition()
      if (start.column <= 1) {
        setStatus('No space before selection', true)
        return
      }
      const line = model.getLineContent(start.lineNumber)
      if (line.charAt(start.column - 2) !== ' ') {
        setStatus('No space before selection', true)
        return
      }
      ed.executeEdits('ntc-visual-unspace', [
        {
          range: new monaco.Range(start.lineNumber, start.column - 1, start.lineNumber, start.column),
          text: '',
        },
      ])
      ed.focus()
    }

    const onKeyDown = (event: KeyboardEvent) => {
      if (modalRef.current || promptRef.current) return
      // Term mode: keys go to the terminal; Esc closes it and returns to Normal.
      if (modeRef.current === 'term') {
        if (event.key === 'Escape') {
          event.preventDefault()
          event.stopPropagation()
          setBottomVisible(false)
          applyMode('normal')
          setStatus('NORMAL')
          window.setTimeout(() => editorRef.current?.focus(), 0)
        }
        return
      }
      const target = event.target as HTMLElement | null
      const tag = target?.tagName
      const inField =
        !!target &&
        (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable)
      const inMonaco = !!target && !!target.closest('.monaco-editor')
      if (inField && !inMonaco) return
      // Monaco's find widget owns its input keys (f opens it in Normal).
      if (target && target.closest('.find-widget')) return

      const mod = event.ctrlKey || event.metaKey
      const key = event.key
      const lower = key.toLowerCase()
      const stop = () => {
        event.preventDefault()
        event.stopPropagation()
      }
      const runEditor = (command: string) => {
        editorRef.current?.trigger('keyboard', command, null)
        editorRef.current?.focus()
      }
      const mode = modeRef.current

      // ── keys shared by every mode ────────────────────────────────────
      if (mod && lower === 's') {
        stop()
        void saveTab()
        return
      }
      if (mod && key === '`') {
        stop()
        setBottomVisible((v) => !v)
        return
      }
      if (mod && lower === 'j' && !event.shiftKey) {
        stop()
        openPrompt('line', mode === 'visual' ? 'visual' : 'normal')
        return
      }

      // ── Insert: Monaco edits; intercept the TUI shortcuts ────────────
      if (mode === 'insert') {
        if (key === 'Escape') {
          stop()
          applyMode('normal')
          setStatus('NORMAL')
          return
        }
        if (event.ctrlKey && event.altKey && lower === 'q') {
          stop()
          openPrompt('query', 'insert')
          return
        }
        if (event.ctrlKey && !event.metaKey) {
          if (lower === 'q') {
            stop()
            applyMode('normal')
            setStatus('NORMAL')
            return
          }
          if (lower === 'g') {
            stop()
            openPrompt('gmode', 'insert')
            return
          }
          if (lower === 'e') {
            stop()
            toggleExplorer()
            return
          }
          if (lower === 't') {
            stop()
            toggleTerminal()
            return
          }
          if (lower === 'w') {
            stop()
            applyMode('visual')
            setStatus('VISUAL')
            return
          }
          if (lower === 'f') {
            stop()
            openFileSearch()
            return
          }
          if (lower === 'b') {
            stop()
            showSidebar('finder')
            return
          }
          if (key === ':' || key === ';') {
            stop()
            openPrompt('command', 'insert')
            return
          }
          if (lower === 'd') {
            stop()
            runEditor('editor.action.addSelectionToNextFindMatch')
            return
          }
          if (lower === 'k') {
            stop()
            runEditor('editor.action.deleteLines')
            return
          }
          if (lower === 'l') {
            stop()
            runEditor('expandLineSelection')
            return
          }
          if (lower === 'm') {
            stop()
            runEditor('editor.action.insertLineAfter')
            return
          }
          if (lower === 'y') {
            stop()
            copySelectionOrLine()
            return
          }
        }
        if (event.altKey && key === 'ArrowUp') {
          stop()
          runEditor('editor.action.moveLinesUpAction')
          return
        }
        if (event.altKey && key === 'ArrowDown') {
          stop()
          runEditor('editor.action.moveLinesDownAction')
          return
        }
        return
      }

      // ── web shortcuts for non-Insert modes ───────────────────────────
      if (mod && lower === 'w') {
        stop()
        void closeActive(false)
        return
      }
      if (mod && lower === 'b') {
        stop()
        setSidebarVisible((v) => !v)
        return
      }

      // Gmode / Query / Command prompts own their keys through the input.
      if (mode === 'gmode' || mode === 'query' || mode === 'command') return

      // ── Visual (TUI modes/visual.rs) ─────────────────────────────────
      if (mode === 'visual') {
        const ed = editorRef.current
        const model = ed?.getModel()
        const sel = ed?.getSelection()
        const pos = ed?.getPosition()

        if (mod && !event.altKey) {
          if (lower === 'l') {
            stop()
            runEditor('expandLineSelection')
            return
          }
          if (lower === 'f') {
            stop()
            openFileSearch()
            return
          }
          if (lower === 'q') {
            stop()
            clearVisualMarks()
            applyMode('normal')
            setStatus('NORMAL')
            return
          }
          if (event.shiftKey && key === 'ArrowLeft') {
            stop()
            runEditor('cursorWordLeftSelect')
            return
          }
          if (event.shiftKey && key === 'ArrowRight') {
            stop()
            runEditor('cursorWordRightSelect')
            return
          }
          if (event.shiftKey && key === 'ArrowUp') {
            stop()
            runEditor('cursorUpSelect')
            return
          }
          if (event.shiftKey && key === 'ArrowDown') {
            stop()
            runEditor('cursorDownSelect')
            return
          }
          if (event.shiftKey && key === 'Home') {
            stop()
            runEditor('cursorTopSelect')
            return
          }
          if (event.shiftKey && key === 'End') {
            stop()
            runEditor('cursorBottomSelect')
            return
          }
          if (lower === 'z' && !event.shiftKey) {
            stop()
            runEditor('undo')
            return
          }
          if (lower === 'y' || (lower === 'z' && event.shiftKey)) {
            stop()
            runEditor('redo')
            return
          }
          return
        }
        if (event.altKey) {
          if (key === 'ArrowUp' || lower === 'k') {
            stop()
            runEditor('editor.action.moveLinesUpAction')
            return
          }
          if (key === 'ArrowDown' || lower === 'j') {
            stop()
            runEditor('editor.action.moveLinesDownAction')
            return
          }
          if (lower === 'h') {
            stop()
            runEditor('editor.action.outdentLines')
            return
          }
          if (lower === 'l') {
            stop()
            runEditor('editor.action.indentLines')
            return
          }
          return
        }
        if (event.shiftKey) {
          if (key === 'ArrowLeft' || key === 'h' || key === 'H' || key === 'a' || key === 'A') {
            stop()
            runEditor('cursorLeftSelect')
            return
          }
          if (key === 'ArrowRight' || key === 'l' || key === 'L' || key === 'd' || key === 'D') {
            stop()
            runEditor('cursorRightSelect')
            return
          }
          if (key === 'ArrowUp' || key === 'k' || key === 'K') {
            stop()
            runEditor('cursorUpSelect')
            return
          }
          if (key === 'ArrowDown' || key === 'j' || key === 'J') {
            stop()
            runEditor('cursorDownSelect')
            return
          }
          if (key === 'Home') {
            stop()
            runEditor('cursorHomeSelect')
            return
          }
          if (key === 'End') {
            stop()
            runEditor('cursorEndSelect')
            return
          }
        }
        switch (key) {
          case 'Escape':
            stop()
            clearVisualMarks()
            collapseSelection()
            applyMode('normal')
            setStatus('NORMAL')
            return
          case 's':
          case 'S':
            stop()
            void saveTab()
            return
          case 'q':
          case 'Q':
            stop()
            openPrompt('query', 'visual')
            return
          case 'w':
          case 'W':
            stop()
            clearVisualMarks()
            setStatus('Marks cleared')
            return
          case 'a': {
            stop()
            if (!ed || !model || !sel) return
            const last = model.getLineCount()
            const full = new monaco.Range(1, 1, last, model.getLineMaxColumn(last))
            if (sel.getStartPosition().lineNumber === 1 &&
              sel.getStartPosition().column === 1 &&
              sel.getEndPosition().lineNumber === last &&
              sel.getEndPosition().column === model.getLineMaxColumn(last)) {
              collapseSelection()
            } else {
              ed.setSelection(new monaco.Selection(full.startLineNumber, full.startColumn, full.endLineNumber, full.endColumn))
              ed.focus()
            }
            return
          }
          case 'c':
          case 'C':
            stop()
            copySelectionOrLine()
            return
          case 'x':
          case 'X':
            stop()
            if (ed && model && sel && !sel.isEmpty()) {
              yankText(model.getValueInRange(sel), false)
              deleteSelection()
            }
            return
          case 'y':
          case 'Y':
            stop()
            if (ed && model && pos) {
              yankText(model.getLineContent(pos.lineNumber), true)
              setStatus('Line yanked')
            }
            return
          case 'p':
          case 'P':
            stop()
            if (ed && sel && yankRef.current) {
              ed.executeEdits('ntc-visual-paste', [{ range: sel, text: yankRef.current }])
              ed.focus()
            }
            return
          case 'i':
          case 'I':
            stop()
            applyMode('insert')
            setStatus('INSERT')
            window.setTimeout(() => editorRef.current?.focus(), 0)
            return
          case 'u':
          case 'U':
            stop()
            runEditor('undo')
            return
          case 'r':
          case 'R':
            stop()
            runEditor('redo')
            return
          case ':':
            stop()
            openPrompt('command', 'visual')
            return
          case 'e':
          case 'E':
            stop()
            setSidebarView('explorer')
            setSidebarVisible(true)
            return
          case 'f':
          case 'F':
            stop()
            openFileSearch()
            return
          case 'g':
          case 'G':
            stop()
            clearVisualMarks()
            collapseSelection()
            openPrompt('gmode', 'visual')
            return
          case ' ':
            stop()
            visualInsertSpace()
            return
          case 'Backspace':
            stop()
            visualBackspaceSpace()
            return
          case 'd':
            stop()
            visualNextOccurrence()
            return
          case 'h':
          case 'ArrowLeft':
            stop()
            collapseSelection()
            runEditor('cursorLeft')
            return
          case 'l':
          case 'ArrowRight':
            stop()
            collapseSelection()
            runEditor('cursorRight')
            return
          case 'k':
          case 'ArrowUp':
            stop()
            collapseSelection()
            runEditor('cursorUp')
            return
          case 'j':
          case 'ArrowDown':
            stop()
            collapseSelection()
            runEditor('cursorDown')
            return
          case 'Home':
            stop()
            collapseSelection()
            toggleHome()
            return
          case 'End':
            stop()
            collapseSelection()
            lineEnd()
            return
          case 'PageUp':
            stop()
            extendPage(-1)
            return
          case 'PageDown':
            stop()
            extendPage(1)
            return
          default:
            if (['Shift', 'Control', 'Alt', 'Meta'].includes(key)) return
            stop()
            return
        }
      }

      // ── Normal (TUI modes/normal.rs) ─────────────────────────────────
      const act = normalAction(key, {
        ctrl: mod,
        alt: event.altKey,
        shift: event.shiftKey,
      })
      switch (act) {
        case 'left':
          stop()
          runEditor('cursorLeft')
          return
        case 'right':
          stop()
          runEditor('cursorRight')
          return
        case 'up':
          stop()
          runEditor('cursorUp')
          return
        case 'down':
          stop()
          runEditor('cursorDown')
          return
        case 'extend-left':
          stop()
          runEditor('cursorLeftSelect')
          return
        case 'extend-right':
          stop()
          runEditor('cursorRightSelect')
          return
        case 'extend-up':
          stop()
          runEditor('cursorUpSelect')
          return
        case 'extend-down':
          stop()
          runEditor('cursorDownSelect')
          return
        case 'extend-line-start':
          stop()
          runEditor('cursorHomeSelect')
          return
        case 'extend-line-end':
          stop()
          runEditor('cursorEndSelect')
          return
        case 'word-left':
          stop()
          runEditor('cursorWordLeft')
          return
        case 'word-right':
          stop()
          runEditor('cursorWordRight')
          return
        case 'file-start':
          stop()
          gotoFileStart()
          return
        case 'file-end':
          stop()
          gotoFileEnd()
          return
        case 'home-toggle':
          stop()
          toggleHome()
          return
        case 'line-end':
          stop()
          lineEnd()
          return
        case 'page-up':
          stop()
          pageMove(-1)
          return
        case 'page-down':
          stop()
          pageMove(1)
          return
        case 'pan-left':
          stop()
          panMove(-1)
          return
        case 'pan-right':
          stop()
          panMove(1)
          return
        case 'insert':
          stop()
          applyMode('insert')
          setStatus('INSERT')
          window.setTimeout(() => editorRef.current?.focus(), 0)
          return
        case 'visual':
          stop()
          collapseSelection()
          clearVisualMarks()
          applyMode('visual')
          setStatus('VISUAL')
          window.setTimeout(() => editorRef.current?.focus(), 0)
          return
        case 'query':
          stop()
          openPrompt('query', 'normal')
          return
        case 'save':
          stop()
          void saveTab()
          return
        case 'new-file':
          stop()
          openPrompt('create-file', 'normal')
          return
        case 'new-dir':
          stop()
          openPrompt('create-dir', 'normal')
          return
        case 'explorer':
          stop()
          toggleExplorer()
          return
        case 'search':
          stop()
          openFileSearch()
          return
        case 'finder':
          stop()
          showSidebar('finder')
          return
        case 'terminal':
          stop()
          toggleTerminal()
          return
        case 'encoding':
          stop()
          openPrompt('encoding', 'normal')
          return
        case 'gmode':
          stop()
          openPrompt('gmode', 'normal')
          return
        case 'command':
          stop()
          openPrompt('command', 'normal')
          return
        case 'help':
          stop()
          showSidebar('help')
          return
        case 'quit':
          stop()
          void quitFlow()
          return
        case 'copy':
          stop()
          copySelectionOrLine()
          return
        case 'clear': {
          stop()
          collapseSelection()
          setStatus('')
          return
        }
        default:
          // Normal never types and never edits: swallow the key unless it is
          // a modifier alone or a browser-reserved shortcut.
          if (['Shift', 'Control', 'Alt', 'Meta'].includes(key)) return
          if (key === 'F5' || key === 'F11' || key === 'F12') return
          if (mod && ['t', 'n', 'r', 'l'].includes(lower)) return
          stop()
          return
      }
    }

    window.addEventListener('keydown', onKeyDown, true)
    return () => window.removeEventListener('keydown', onKeyDown, true)
  }, [
    applyMode,
    closeActive,
    copySelectionOrLine,
    deleteSelection,
    gotoFileEnd,
    gotoFileStart,
    lineEnd,
    openFileSearch,
    openPrompt,
    pageMove,
    panMove,
    quitFlow,
    saveTab,
    setStatus,
    showSidebar,
    toggleExplorer,
    toggleHome,
    toggleTerminal,
    yankText,
  ])

  const handleEditorChange = useCallback((path: string | null, content: string) => {
    if (path === null) return
    setTabs((prev) =>
      prev.map((t) => (t.path === path ? { ...t, content, dirty: content !== t.savedContent } : t)),
    )
  }, [])

  const handleCursor = useCallback((line: number, column: number) => {
    const path = activeRef.current
    if (path === null) return
    setTabs((prev) =>
      prev.map((t) =>
        t.path === path && (t.cursor?.line !== line || t.cursor?.column !== column)
          ? { ...t, cursor: { line, column } }
          : t,
      ),
    )
  }, [])

  const handleEditorReady = useCallback((ed: Editor | null) => {
    editorRef.current = ed
  }, [])

  const activeTab = useMemo(
    () => tabs.find((t) => t.path === activePath) ?? null,
    [tabs, activePath],
  )
  const editorReadOnly =
    !info?.local_only || mode !== 'insert' || !activeTab || activeTab.binary || activeTab.path === null

  const promptSuggestions = useMemo(() => {
    if (!prompt) return []
    return promptCompletions(prompt.kind, prompt.value)
  }, [prompt])

  const promptGhostText = useMemo(() => {
    if (!prompt) return ''
    return promptGhost(prompt.kind, prompt.value)
  }, [prompt])

  const promptLabel = useMemo(() => {
    if (!prompt) return ''
    switch (prompt.kind) {
      case 'query':
        return '/'
      case 'command':
        return ':'
      case 'gmode':
        return 'g'
      case 'line':
        return 'line'
      case 'create-file':
        return 'n'
      case 'create-dir':
        return 'm'
      case 'encoding':
        return 'enc'
      default:
        return ':'
    }
  }, [prompt])

  const activityItems: Array<{ view: SidebarView; icon: string; title: string }> = [
    { view: 'explorer', icon: 'F', title: 'Explorer' },
    { view: 'search', icon: 'S', title: 'Search (gs)' },
    { view: 'finder', icon: 'B', title: 'File finder (t)' },
    { view: 'git', icon: 'G', title: 'Git' },
    { view: 'run', icon: 'R', title: 'Run' },
    { view: 'theme', icon: 'C', title: 'Color theme' },
    { view: 'help', icon: '?', title: 'Help' },
  ]

  const startSidebarResize = (event: ReactMouseEvent) => {
    event.preventDefault()
    const startX = event.clientX
    const startW = sidebarWidth
    const move = (ev: MouseEvent) => {
      setSidebarWidth(Math.max(180, Math.min(560, startW + ev.clientX - startX)))
    }
    const up = () => {
      window.removeEventListener('mousemove', move)
      window.removeEventListener('mouseup', up)
      document.body.classList.remove('resizing')
    }
    document.body.classList.add('resizing')
    window.addEventListener('mousemove', move)
    window.addEventListener('mouseup', up)
  }

  const startBottomResize = (event: ReactMouseEvent) => {
    event.preventDefault()
    const startY = event.clientY
    const startH = bottomHeight
    const move = (ev: MouseEvent) => {
      const next = startH + (startY - ev.clientY)
      setBottomHeight(Math.max(120, Math.min(window.innerHeight - 180, next)))
    }
    const up = () => {
      window.removeEventListener('mousemove', move)
      window.removeEventListener('mouseup', up)
      document.body.classList.remove('resizing')
    }
    document.body.classList.add('resizing')
    window.addEventListener('mousemove', move)
    window.addEventListener('mouseup', up)
  }

  return (
    <div className="app">
      <header className="titlebar">
        <div className="brand">
          <span className="brand-mark">ntc</span>
          <span className="brand-name">editor</span>
        </div>
        <button
          className="title-btn"
          title="Toggle sidebar (Ctrl+B)"
          onClick={() => setSidebarVisible((v) => !v)}
        >
          Menu
        </button>
        <button
          className="workspace-chip"
          title={`${root} — click to change workspace root`}
          onClick={() => {
            prevModeRef.current = 'normal'
            updatePrompt({ kind: 'command', value: 'cd ' })
            applyMode('command')
          }}
        >
          {root || 'workspace'}
        </button>
        <div className="title-spacer" />
        {info && !info.local_only && <span className="badge warn">LAN read-only</span>}
        {info?.auth_required && <span className="badge">auth</span>}
        {gitBranch && <span className="badge git-badge-title">G {gitBranch}</span>}
        <span className="title-version">v{info?.version ?? '…'}</span>
        <button
          className="title-btn"
          title="Toggle panel (Ctrl+`)"
          onClick={() => setBottomVisible((v) => !v)}
        >
          Panel
        </button>
      </header>

      <div className="main">
        <nav className="activity-bar" aria-label="Activity bar">
          {activityItems.map((item) => (
            <button
              key={item.view}
              className={`activity-btn ${sidebarView === item.view && sidebarVisible ? 'active' : ''}`}
              title={item.title}
              onClick={() => {
                if (sidebarView === item.view && sidebarVisible) setSidebarVisible(false)
                else showSidebar(item.view)
              }}
            >
              <span className="activity-icon">{item.icon}</span>
            </button>
          ))}
          <div className="activity-spacer" />
          <button
            className="activity-btn"
            title="Terminal panel"
            onClick={toggleTerminal}
          >
            <span className="activity-icon">T</span>
          </button>
        </nav>

        {sidebarVisible && (
          <>
            <aside className="sidebar" style={{ width: sidebarWidth }}>
              {sidebarView === 'explorer' && (
                <Explorer
                  root={root}
                  refreshKey={refreshKey}
                  onOpenFile={(path) => void openFile(path)}
                  onStatus={setStatus}
                  promptInput={promptInput}
                  confirmAction={confirmAction}
                />
              )}
              {sidebarView === 'search' && (
                <SearchPanel onOpen={(path, line) => void openFile(path, line)} onStatus={setStatus} />
              )}
              {sidebarView === 'finder' && (
                <FileFinderPanel
                  onOpen={(path, line) => void openFile(path, line)}
                  onStatus={setStatus}
                />
              )}
              {sidebarView === 'git' && (
                <GitPanel
                  refreshKey={refreshKey}
                  activePath={activePath}
                  onOpen={(path, line) => void openFile(path, line)}
                  onStatus={setStatus}
                />
              )}
              {sidebarView === 'run' && (
                <RunPanel activePath={activePath} onStatus={setStatus} />
              )}
              {sidebarView === 'theme' && (
                <ThemePanel themes={themes} current={themeName} onSelect={(name) => void applyTheme(name)} />
              )}
              {(sidebarView === 'help' || sidebarView === 'settings') && <HelpPanel />}
            </aside>
            <div className="resizer vertical" onMouseDown={startSidebarResize} />
          </>
        )}

        <section className="workbench">
          <div className="tabbar">
            <Tabs
              tabs={tabs}
              activePath={activePath}
              onSelect={(path) => setActivePath(path)}
              onClose={(path) => void closeTab(path)}
            />
            <div className="tabbar-actions">
              <button
                title="Save active file (Ctrl+S)"
                disabled={!activeTab || activeTab.path === null}
                onClick={() => void saveTab()}
              >
                Ctrl+S
              </button>
            </div>
          </div>

          <div className="editor-area">
            <EditorPane
              tabs={tabs}
              activePath={activePath}
              readOnly={editorReadOnly}
              palette={palette}
              wordWrap={wordWrap}
              onChange={handleEditorChange}
              onCursor={handleCursor}
              onReady={handleEditorReady}
            />
            {!activeTab && (
              <div className="editor-empty">
                <div className="empty-logo">ntc</div>
                <div className="empty-title">No file open</div>
                <div className="empty-hint">
                  Open a file from the Explorer, press <kbd>b</kbd> for the file finder, or press{' '}
                  <kbd>:</kbd> and type <code>ne &lt;path&gt;</code>.
                </div>
                <div className="empty-keys">
                  <span>
                    <kbd>:</kbd> command
                  </span>
                  <span>
                    <kbd>q</kbd> query
                  </span>
                  <span>
                    <kbd>i</kbd> insert
                  </span>
                  <span>
                    <kbd>g</kbd> gmode
                  </span>
                  <span>
                    <kbd>?</kbd> help
                  </span>
                </div>
              </div>
            )}
          </div>

          {bottomVisible && <div className="resizer horizontal" onMouseDown={startBottomResize} />}

          <div
            className={`bottom-panel ${bottomVisible ? '' : 'hidden'}`}
            style={bottomVisible ? { height: bottomHeight } : undefined}
          >
            <div className="bottom-tabs">
              <button
                className={bottomView === 'terminal' ? 'active' : ''}
                onClick={() => {
                  setBottomView('terminal')
                  setBottomVisible(true)
                }}
              >
                Terminal
              </button>
              <button
                className={bottomView === 'run' ? 'active' : ''}
                onClick={() => {
                  setBottomView('run')
                  setBottomVisible(true)
                }}
              >
                Run
              </button>
              <button
                className={bottomView === 'output' ? 'active' : ''}
                onClick={() => {
                  setBottomView('output')
                  setBottomVisible(true)
                }}
              >
                Output
              </button>
              <div className="bottom-spacer" />
              <button
                title="Clear output"
                onClick={() => setOutputLog([])}
                disabled={bottomView !== 'output'}
              >
                Clear
              </button>
              <button title="Hide panel" onClick={() => setBottomVisible(false)}>
                ×
              </button>
            </div>
            <div className="bottom-body">
              <div
                className="bottom-view terminal-view"
                style={{ display: bottomView === 'terminal' ? 'flex' : 'none' }}
              >
                <TerminalPanel
                  ref={terminalRef}
                  palette={palette}
                  visible={bottomVisible && bottomView === 'terminal'}
                  onStatus={(msg) => setStatus(msg)}
                />
              </div>
              <div
                className="bottom-view run-view"
                style={{ display: bottomView === 'run' ? 'flex' : 'none' }}
              >
                <RunPanel activePath={activePath} onStatus={setStatus} />
              </div>
              <div
                className="bottom-view output-view"
                style={{ display: bottomView === 'output' ? 'flex' : 'none' }}
              >
                <pre className="output-pre output-log">{outputLog.join('\n') || '(no output yet)'}</pre>
              </div>
            </div>
          </div>
        </section>
      </div>

      {prompt && (
        <div className="prompt-bar">
          <span className="prompt-label">{promptLabel}</span>
          <input
            ref={promptInputRef}
            className="prompt-input"
            autoFocus
            spellCheck={false}
            value={prompt.value}
            placeholder={
              prompt.kind === 'command'
                ? 'command: w, q, wq, ne, cd, theme, run, !cmd'
                : prompt.kind === 'query'
                  ? 'query: s "text", l N, sa, sal, sl, rp old new, add, rm, set, z, up, low, qal'
                  : prompt.kind === 'gmode'
                    ? 'gmode: t/T, qt, aqt, n <file>, m <dir>, <line>, u, r, i, v, e, q'
                    : prompt.kind === 'line'
                      ? 'go to line'
                      : prompt.kind === 'create-file'
                        ? 'new file name — Enter creates (init template), Esc cancels'
                        : prompt.kind === 'create-dir'
                          ? 'new directory name — Enter creates, Esc cancels'
                          : 'encoding: utf-8, utf-16le, windows-1252, shift_jis, ...'
            }
            onChange={(e) => updatePrompt({ ...prompt, value: e.target.value })}
            onKeyDown={(e) => {
              if (e.key === 'Escape') {
                e.preventDefault()
                cancelPrompt()
              } else if (e.key === 'Enter') {
                e.preventDefault()
                void submitPrompt(prompt.value)
              } else if (e.key === 'Tab') {
                e.preventDefault()
                const suggestion = promptSuggestions[0]
                if (suggestion) updatePrompt({ ...prompt, value: suggestion })
              } else if (e.key === 'End' || (e.ctrlKey && e.key.toLowerCase() === 'e')) {
                if (promptGhostText) {
                  e.preventDefault()
                  updatePrompt({ ...prompt, value: prompt.value + promptGhostText })
                }
              } else if (e.key === 'ArrowRight') {
                const input = e.currentTarget
                if (
                  promptGhostText &&
                  input.selectionStart === prompt.value.length &&
                  input.selectionEnd === prompt.value.length
                ) {
                  e.preventDefault()
                  updatePrompt({ ...prompt, value: prompt.value + promptGhostText })
                }
              }
            }}
          />
          {promptGhostText && (
            <span className="prompt-ghost" aria-hidden="true">
              {promptGhostText}
            </span>
          )}
          {promptSuggestions.length > 0 && (
            <div className="prompt-suggest">
              {promptSuggestions.map((suggestion) => (
                <button
                  key={suggestion}
                  onMouseDown={(e) => e.preventDefault()}
                  onClick={() => updatePrompt({ ...prompt, value: suggestion })}
                >
                  {suggestion}
                </button>
              ))}
            </div>
          )}
        </div>
      )}

      <footer className="status-bar">
        <div className="status-left">
          <span className={`mode-badge mode-${mode}`}>{MODE_LABELS[mode]}</span>
          {activeTab?.dirty && <span className="status-item dirty" title="Unsaved changes">*</span>}
          <span className="status-item path" title={activeTab?.path ?? activeTab?.name ?? ''}>
            {activeTab?.path ?? activeTab?.name ?? 'no file'}
          </span>
          <span className="status-item">
            Ln {activeTab?.cursor?.line ?? 1}, Col {activeTab?.cursor?.column ?? 1}
          </span>
          <span className="status-item status-hint" title={modeHint(mode)}>
            {modeHint(mode)}
          </span>
        </div>
        <div className="status-right">
          <span className={`status-message ${statusError ? 'error' : ''}`}>{statusText}</span>
          {gitBranch && <span className="status-item">G {gitBranch}</span>}
          {activeTab && <span className="status-item">{activeTab.language}</span>}
          {activeTab && (
            <span className="status-item">
              {activeTab.encoding}
              {activeTab.eol ? `/${activeTab.eol}` : ''}
            </span>
          )}
          <span className="status-item">{wordWrap ? 'wrap' : 'nowrap'}</span>
          <span className="status-item">{themeName}</span>
          {info && !info.local_only && <span className="status-item warn">read-only</span>}
        </div>
      </footer>

      {statusError && (
        <div className="toast error" onClick={() => setStatusError(false)} title="Dismiss">
          {statusText}
        </div>
      )}

      {modal && modal.kind === 'input' && (
        <InputDialog
          title={modal.title}
          initial={modal.initial}
          onSubmit={(value) => {
            const current = modal
            setModal(null)
            current.resolve(value.trim() ? value : null)
            window.setTimeout(() => editorRef.current?.focus(), 0)
          }}
          onCancel={() => {
            const current = modal
            setModal(null)
            current.resolve(null)
            window.setTimeout(() => editorRef.current?.focus(), 0)
          }}
        />
      )}
      {modal && modal.kind === 'confirm' && (
        <ConfirmDialog
          title={modal.title}
          message={modal.message}
          onConfirm={() => {
            const current = modal
            setModal(null)
            current.resolve(true)
          }}
          onCancel={() => {
            const current = modal
            setModal(null)
            current.resolve(false)
          }}
        />
      )}
    </div>
  )
}



