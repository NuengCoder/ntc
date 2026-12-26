import { useCallback, useEffect, useRef, useState } from 'react'
import { api } from '../api'
import type { BlameLine, FindResult, GitStatusResponse, SearchMatch } from '../types'
import {
  BUILTIN_ALIASES,
  GMODE_HELP,
  INSERT_HELP,
  NORMAL_HELP,
  QUERY_HELP,
  VISUAL_HELP,
  WEB_DIFFERENCES,
} from '../ModeController'

interface SearchProps {
  onOpen: (path: string, line?: number) => void
  onStatus: (msg: string, error?: boolean) => void
}

export function SearchPanel({ onOpen, onStatus }: SearchProps) {
  const [q, setQ] = useState('')
  const [results, setResults] = useState<SearchMatch[]>([])
  const [loading, setLoading] = useState(false)
  const seq = useRef(0)

  useEffect(() => {
    if (!q.trim()) {
      setResults([])
      return
    }
    const id = ++seq.current
    const timer = window.setTimeout(async () => {
      setLoading(true)
      try {
        const res = await api.search(q)
        if (id === seq.current) setResults(res.results)
      } catch (e) {
        if (id === seq.current) onStatus((e as Error).message, true)
      } finally {
        if (id === seq.current) setLoading(false)
      }
    }, 250)
    return () => window.clearTimeout(timer)
  }, [q, onStatus])

  return (
    <div className="side-panel">
      <div className="panel-header">
        <span>SEARCH (gs)</span>
      </div>
      <div className="panel-pad">
        <input
          className="panel-input"
          placeholder="Search file contents…"
          value={q}
          onChange={(e) => setQ(e.target.value)}
          autoFocus
        />
        {loading && <div className="panel-hint">searching…</div>}
        <div className="list">
          {results.map((r, i) => (
            <button
              key={`${r.file}:${r.line}:${i}`}
              className="list-row"
              onClick={() => onOpen(r.file, r.line)}
              title={`${r.file}:${r.line}`}
            >
              <div className="list-primary">
                {r.file}
                <span className="list-badge">:{r.line}</span>
              </div>
              <div className="list-secondary">{r.text.trim()}</div>
            </button>
          ))}
          {!loading && q.trim() && results.length === 0 && (
            <div className="panel-hint">no matches</div>
          )}
        </div>
      </div>
    </div>
  )
}

interface FinderProps {
  onOpen: (path: string, line?: number) => void
  onStatus: (msg: string, error?: boolean) => void
}

export function FileFinderPanel({ onOpen, onStatus }: FinderProps) {
  const [q, setQ] = useState('')
  const [results, setResults] = useState<FindResult[]>([])
  const [loading, setLoading] = useState(false)
  const seq = useRef(0)

  useEffect(() => {
    const id = ++seq.current
    const timer = window.setTimeout(async () => {
      setLoading(true)
      try {
        const res = await api.find(q)
        if (id === seq.current) setResults(res.results)
      } catch (e) {
        if (id === seq.current) onStatus((e as Error).message, true)
      } finally {
        if (id === seq.current) setLoading(false)
      }
    }, 150)
    return () => window.clearTimeout(timer)
  }, [q, onStatus])

  return (
    <div className="side-panel">
      <div className="panel-header">
        <span>FILE FINDER</span>
      </div>
      <div className="panel-pad">
        <input
          className="panel-input"
          placeholder="Fuzzy find files…"
          value={q}
          autoFocus
          onChange={(e) => setQ(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && results.length > 0) {
              e.preventDefault()
              onOpen(results[0].path)
            }
          }}
        />
        {loading && <div className="panel-hint">searching…</div>}
        <div className="list">
          {results.map((r) => (
            <button
              key={r.path}
              className="list-row"
              onClick={() => onOpen(r.path)}
              title={r.path}
            >
              <div className="list-primary">{r.name}</div>
              <div className="list-secondary">{r.path}</div>
            </button>
          ))}
          {!loading && results.length === 0 && <div className="panel-hint">no files</div>}
        </div>
      </div>
    </div>
  )
}

interface GitProps {
  refreshKey: number
  activePath: string | null
  onOpen: (path: string, line?: number) => void
  onStatus: (msg: string, error?: boolean) => void
}

export function GitPanel({ refreshKey, activePath, onOpen, onStatus }: GitProps) {
  const [status, setStatus] = useState<GitStatusResponse | null>(null)
  const [selected, setSelected] = useState<string | null>(null)
  const [diff, setDiff] = useState('')
  const [blame, setBlame] = useState<BlameLine[]>([])
  const [mode, setMode] = useState<'diff' | 'blame'>('diff')
  const [loading, setLoading] = useState(false)

  const loadStatus = useCallback(async () => {
    try {
      const res = await api.gitStatus()
      setStatus(res)
    } catch (e) {
      onStatus((e as Error).message, true)
    }
  }, [onStatus])

  useEffect(() => {
    void loadStatus()
  }, [refreshKey, loadStatus])

  const target = selected || activePath
  const loadView = useCallback(async () => {
    if (!target) return
    setLoading(true)
    try {
      const [d, b] = await Promise.all([api.gitDiff(target), api.gitBlame(target)])
      setDiff(d.diff)
      setBlame(b.lines)
    } catch (e) {
      onStatus((e as Error).message, true)
      setDiff('')
      setBlame([])
    } finally {
      setLoading(false)
    }
  }, [target, onStatus])

  useEffect(() => {
    void loadView()
  }, [loadView, refreshKey])

  return (
    <div className="side-panel">
      <div className="panel-header">
        <span>GIT</span>
        <div className="panel-actions">
          <button title="Refresh" onClick={() => void loadStatus()}>
            ⟳
          </button>
        </div>
      </div>
      <div className="panel-pad git-pad">
        {!status ? (
          <div className="panel-hint">loading…</div>
        ) : !status.is_repo ? (
          <div className="panel-hint">Not a git repository</div>
        ) : (
          <>
            <div className="git-branch">
              G {status.branch || 'detached'}
              {status.ahead > 0 && <span> ↑{status.ahead}</span>}
              {status.behind > 0 && <span> ↓{status.behind}</span>}
            </div>
            <div className="list git-list">
              {status.files.length === 0 && <div className="panel-hint">clean working tree</div>}
              {status.files.map((f) => (
                <button
                  key={f.path}
                  className={`list-row ${selected === f.path ? 'active' : ''}`}
                  onClick={() => {
                    setSelected(f.path)
                    const line = f.path.split(':')[1]
                    onOpen(f.path.split(':')[0], line ? Number(line) : undefined)
                  }}
                  title={f.path}
                >
                  <span className={`git-status-code s-${f.status}`}>{f.status}</span>
                  <span className="list-primary">{f.path}</span>
                </button>
              ))}
            </div>
            {status.files.length > 0 && (
              <div className="git-view">
                <div className="mini-tabs">
                  <button
                    className={mode === 'diff' ? 'active' : ''}
                    onClick={() => setMode('diff')}
                  >
                    Diff
                  </button>
                  <button
                    className={mode === 'blame' ? 'active' : ''}
                    onClick={() => setMode('blame')}
                  >
                    Blame
                  </button>
                  <button onClick={() => void loadView()} title="Reload">
                    ⟳
                  </button>
                </div>
                {loading ? (
                  <div className="panel-hint">loading…</div>
                ) : mode === 'diff' ? (
                  <pre className="output-pre diff-pre">{diff || '(no diff — file is clean or untracked)'}</pre>
                ) : (
                  <div className="blame-list">
                    {blame.length === 0 && <div className="panel-hint">no blame data</div>}
                    {blame.map((b) => (
                      <div key={b.line} className="blame-row">
                        <span className="blame-line">{b.line}</span>
                        <span className="blame-meta" title={`${b.commit} ${b.author} ${b.summary}`}>
                          {b.commit} {b.author}
                        </span>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            )}
          </>
        )}
      </div>
    </div>
  )
}

interface RunProps {
  activePath: string | null
  onStatus: (msg: string, error?: boolean) => void
}

export function RunPanel({ activePath, onStatus }: RunProps) {
  const [command, setCommand] = useState('')
  const [output, setOutput] = useState('')
  const [running, setRunning] = useState(false)
  const [exitCode, setExitCode] = useState<number | null>(null)

  const runCommand = async () => {
    if (!command.trim()) return
    setRunning(true)
    setOutput((o) => `${o}${o ? '\n' : ''}$ ${command}\n`)
    try {
      const res = await api.exec(command)
      setOutput((o) => `${o}${res.output}${res.output && !res.output.endsWith('\n') ? '\n' : ''}`)
      setExitCode(res.code)
      onStatus(`Command exited with ${res.code ?? '?'}`)
    } catch (e) {
      setOutput((o) => `${o}[error] ${(e as Error).message}\n`)
      onStatus((e as Error).message, true)
    } finally {
      setRunning(false)
    }
  }

  const runFile = async () => {
    if (!activePath) {
      onStatus('No active file to run', true)
      return
    }
    setRunning(true)
    try {
      const res = await api.run(activePath)
      setOutput((o) => `${o}${o ? '\n' : ''}${(res as unknown as { command?: string }).command ? `$ ${(res as unknown as { command?: string }).command}\n` : ''}${res.output}\n`)
      setExitCode(res.code)
      onStatus(`Run finished with ${res.code ?? '?'}`)
    } catch (e) {
      onStatus((e as Error).message, true)
    } finally {
      setRunning(false)
    }
  }

  return (
    <div className="side-panel">
      <div className="panel-header">
        <span>RUN</span>
      </div>
      <div className="panel-pad">
        <div className="run-row">
          <input
            className="panel-input"
            placeholder="Shell command in workspace…"
            value={command}
            onChange={(e) => setCommand(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') void runCommand()
            }}
          />
          <button disabled={running} onClick={() => void runCommand()}>
            Run
          </button>
        </div>
        <div className="run-row">
          <button className="wide" disabled={running || !activePath} onClick={() => void runFile()}>
            Run active file (:run)
          </button>
        </div>
        <div className="panel-hint">
          {activePath ? `Active: ${activePath}` : 'No active file'} · exit: {exitCode ?? '—'}
        </div>
        <pre className="output-pre">{output || '(no output yet)'}</pre>
      </div>
    </div>
  )
}

interface ThemeProps {
  themes: string[]
  current: string
  onSelect: (name: string) => void
}

export function ThemePanel({ themes, current, onSelect }: ThemeProps) {
  return (
    <div className="side-panel">
      <div className="panel-header">
        <span>COLOR THEME</span>
      </div>
      <div className="panel-pad">
        <div className="panel-hint">Current: {current}</div>
        <div className="list">
          {themes.map((name) => (
            <button
              key={name}
              className={`list-row ${name === current ? 'active' : ''}`}
              onClick={() => onSelect(name)}
            >
              <span className="list-primary">
                {name === current ? '* ' : '  '}
                {name}
              </span>
            </button>
          ))}
          {themes.length === 0 && <div className="panel-hint">no themes</div>}
        </div>
      </div>
    </div>
  )
}

function HelpRows({ rows }: { rows: Array<[string, string]> }) {
  return (
    <>
      {rows.map(([k, d]) => (
        <div className="help-row" key={k}>
          <kbd>{k}</kbd>
          <span>{d}</span>
        </div>
      ))}
    </>
  )
}

export function HelpPanel() {
  return (
    <div className="side-panel help-panel">
      <div className="panel-header">
        <span>HELP - ntc editor (TUI keys)</span>
      </div>
      <div className="panel-pad scroll">
        <div className="help-section">Normal mode (home)</div>
        <HelpRows rows={NORMAL_HELP} />
        <div className="help-section">Insert mode</div>
        <HelpRows rows={INSERT_HELP} />
        <div className="help-section">Visual mode (v)</div>
        <HelpRows rows={VISUAL_HELP} />
        <div className="help-section">Query mode (q, Enter runs and stays, ; chains)</div>
        <HelpRows rows={QUERY_HELP} />
        <div className="help-section">Gmode (g, type, Enter)</div>
        <HelpRows rows={GMODE_HELP} />
        <div className="help-section">Commands (: or ;)</div>
        {BUILTIN_ALIASES.map((a) => (
          <div className="help-row" key={a.name}>
            <kbd>:{a.name}</kbd>
            <span>{a.description}</span>
          </div>
        ))}
        <div className="help-section">Web differences</div>
        {WEB_DIFFERENCES.map((d, i) => (
          <div className="help-row" key={i}>
            <span>{d}</span>
          </div>
        ))}
      </div>
    </div>
  )
}
