import type {
  BlameLine,
  CompleteItem,
  EditorInfo,
  ExecResult,
  FileData,
  FindResult,
  GitStatusResponse,
  SearchMatch,
  SessionData,
  ThemeData,
  TreeResponse,
} from './types'

export class ApiError extends Error {
  status: number
  data: unknown
  constructor(status: number, message: string, data?: unknown) {
    super(message)
    this.status = status
    this.data = data
  }
}

async function request<T>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, {
    credentials: 'same-origin',
    ...init,
    headers: {
      ...(init?.body ? { 'Content-Type': 'application/json' } : {}),
      ...(init?.headers || {}),
    },
  })
  const text = await res.text()
  let data: unknown = null
  if (text) {
    try {
      data = JSON.parse(text)
    } catch {
      data = text
    }
  }
  if (!res.ok) {
    const message =
      data && typeof data === 'object' && data !== null && 'error' in data
        ? String((data as { error: unknown }).error)
        : `HTTP ${res.status}`
    throw new ApiError(res.status, message, data)
  }
  return data as T
}

function qs(params: Record<string, string | number | undefined | null>): string {
  const sp = new URLSearchParams()
  for (const [k, v] of Object.entries(params)) {
    if (v !== undefined && v !== null) sp.set(k, String(v))
  }
  const s = sp.toString()
  return s ? `?${s}` : ''
}

const json = (method: string, body: unknown): RequestInit => ({
  method,
  body: JSON.stringify(body),
})

export const api = {
  info: () => request<EditorInfo>('/api/editor/info'),
  theme: () => request<{ name: string; theme: ThemeData; themes: string[] }>('/api/theme'),
  setTheme: (name: string) =>
    request<{ name: string; theme: ThemeData; themes: string[] }>(
      '/api/theme',
      json('POST', { name }),
    ),
  tree: (path = '') => request<TreeResponse>(`/api/fs/tree${qs({ path })}`),
  readFile: (path: string, encoding = 'utf-8') =>
    request<FileData>(`/api/fs/file${qs({ path, encoding })}`),
  saveFile: (path: string, content: string, base_hash?: string, encoding?: string) =>
    request<{
      path: string
      hash: string
      mtime: number
      size: number
      encoding: string
      eol?: string
    }>(
      '/api/fs/file',
      json('PUT', { path, content, base_hash, encoding }),
    ),
  create: (path: string, kind: 'file' | 'dir' | 'template_simple' | 'template_super') =>
    request<{ path: string }>('/api/fs/create', json('POST', { path, kind })),
  rename: (from: string, to: string) =>
    request<{ path: string }>('/api/fs/rename', json('POST', { from, to })),
  remove: (path: string) =>
    request<{ ok: boolean }>('/api/fs/delete', json('POST', { path })),
  copy: (from: string, to: string) =>
    request<{ path: string }>('/api/fs/copy', json('POST', { from, to })),
  find: (q: string) =>
    request<{ results: FindResult[] }>(
      `/api/fs/find${qs({ q })}`,
    ),
  search: (q: string, dir = '') =>
    request<{ results: SearchMatch[] }>(
      `/api/search${qs({ q, dir })}`,
    ),
  gitStatus: () => request<GitStatusResponse>('/api/git/status'),
  gitDiff: (path: string) =>
    request<{ diff: string; path: string }>(`/api/git/diff${qs({ path })}`),
  gitBlame: (path: string) =>
    request<{ lines: BlameLine[]; raw: string }>(`/api/git/blame${qs({ path })}`),
  complete: (path: string, line: number, col: number, content: string) =>
    request<{ items: CompleteItem[]; prefix: string; sig?: string | null }>(
      `/api/lsp/complete${qs({ path, line, col })}`,
      json('POST', { content }),
    ),
  hover: (path: string, line: number, col: number, content: string) =>
    request<{ hover: string | null }>(
      `/api/lsp/hover${qs({ path, line, col })}`,
      json('POST', { content }),
    ),
  exec: (command: string, cwd?: string) =>
    request<ExecResult>('/api/exec', json('POST', { command, cwd })),
  run: (file: string, save = true) =>
    request<ExecResult>('/api/run', json('POST', { file, save })),
  getSession: () => request<SessionData>('/api/session'),
  saveSession: (session: SessionData) =>
    request<{ ok: boolean }>('/api/session', json('POST', session)),
  cd: (path: string) =>
    request<{ root: string }>('/api/workspace/cd', json('POST', { path })),
  gosc: (q: string) =>
    request<{ root: string; matches: string[] }>(`/api/workspace/gosc${qs({ q })}`),
}

export function wsUrl(path: string): string {
  const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:'
  return `${proto}//${window.location.host}${path}`
}
