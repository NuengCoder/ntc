import type {
  Difficulty,
  GameKind,
  Mode,
  OnlineInfo,
  OnlineMe,
  OnlineRoomDetails,
  OnlineRoomState,
  OnlineRoomSummary,
  SettingsMap,
  XoState,
} from './types'

export class ApiError extends Error {
  status: number
  code: string

  constructor(status: number, code: string, message: string) {
    super(message)
    this.name = 'ApiError'
    this.status = status
    this.code = code
  }
}

async function api<T>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, init)
  if (!res.ok) {
    const text = await res.text()
    let code = `http_${res.status}`
    let msg = text
    try {
      const j = JSON.parse(text)
      code = j.error || code
      msg = j.message || j.error || text
    } catch {
      /* plain body */
    }
    throw new ApiError(res.status, code, msg || `HTTP ${res.status}`)
  }
  return res.json()
}

const json = { 'Content-Type': 'application/json' }

// ── Local game ────────────────────────────────────────────────────────────

export function getXoState(signal?: AbortSignal): Promise<XoState> {
  return api('/api/xo/state', signal ? { signal } : undefined)
}

export function newXoGame(opts: {
  mode: Mode
  kind?: GameKind
  difficulty?: Difficulty
  names?: string[]
}): Promise<XoState> {
  return api('/api/xo/new', {
    method: 'POST',
    headers: json,
    body: JSON.stringify(opts),
  })
}

export function postXoMove(x: number, y: number): Promise<XoState> {
  return api('/api/xo/move', {
    method: 'POST',
    headers: json,
    body: JSON.stringify({ x, y }),
  })
}

export function postXoUndo(): Promise<XoState> {
  return api('/api/xo/undo', { method: 'POST', headers: json, body: '{}' })
}

export function postXoRematch(): Promise<XoState> {
  return api('/api/xo/rematch', { method: 'POST', headers: json, body: '{}' })
}

export function postXoResign(): Promise<XoState> {
  return api('/api/xo/resign', { method: 'POST', headers: json, body: '{}' })
}

export function postXoBotMove(): Promise<XoState> {
  return api('/api/xo/bot-move', { method: 'POST', headers: json, body: '{}' })
}

// ── Settings ──────────────────────────────────────────────────────────────

export function getSettings(): Promise<SettingsMap> {
  return api('/api/xo/settings')
}

export function saveSettings(values: SettingsMap): Promise<SettingsMap> {
  return api('/api/xo/settings', {
    method: 'POST',
    headers: json,
    body: JSON.stringify(values),
  })
}

// ── Online ────────────────────────────────────────────────────────────────

export function getOnlineInfo(): Promise<OnlineInfo> {
  return api('/api/online/info')
}

export function getOnlineMe(): Promise<OnlineMe> {
  return api('/api/online/me')
}

export function onlineLogin(name: string): Promise<{ guest: { name: string } }> {
  return api('/api/online/login', {
    method: 'POST',
    headers: json,
    body: JSON.stringify({ name }),
  })
}

export function onlineLogout(): Promise<{ ok: boolean }> {
  return api('/api/online/logout', { method: 'POST', headers: json, body: '{}' })
}

export function listOnlineRooms(q = ''): Promise<{ rooms: OnlineRoomSummary[]; count: number }> {
  return api(`/api/online/rooms?q=${encodeURIComponent(q)}`)
}

export function createOnlineRoom(body: {
  name: string
  password?: string
  mode: Mode
  max_players: number
}): Promise<{ room: OnlineRoomSummary }> {
  return api('/api/online/rooms', {
    method: 'POST',
    headers: json,
    body: JSON.stringify(body),
  })
}

export function quickJoinOnline(): Promise<{ room: OnlineRoomSummary }> {
  return api('/api/online/quick-join', { method: 'POST', headers: json, body: '{}' })
}

export function getOnlineRoom(id: string): Promise<OnlineRoomDetails> {
  return api(`/api/online/rooms/${encodeURIComponent(id)}`)
}

export function joinOnlineRoom(id: string, password?: string): Promise<{ room: OnlineRoomSummary }> {
  return api(`/api/online/rooms/${encodeURIComponent(id)}/join`, {
    method: 'POST',
    headers: json,
    body: JSON.stringify(password ? { password } : {}),
  })
}

export function leaveOnlineRoom(id: string): Promise<{ ok: boolean }> {
  return api(`/api/online/rooms/${encodeURIComponent(id)}/leave`, {
    method: 'POST',
    headers: json,
    body: '{}',
  })
}

export function getOnlineRoomState(id: string): Promise<OnlineRoomState> {
  return api(`/api/online/rooms/${encodeURIComponent(id)}/state`)
}

export function postOnlineMove(id: string, x: number, y: number): Promise<OnlineRoomState> {
  return api(`/api/online/rooms/${encodeURIComponent(id)}/move`, {
    method: 'POST',
    headers: json,
    body: JSON.stringify({ x, y }),
  })
}

export function postOnlineStart(id: string): Promise<OnlineRoomState> {
  return api(`/api/online/rooms/${encodeURIComponent(id)}/start`, {
    method: 'POST',
    headers: json,
    body: '{}',
  })
}

export function postOnlineResign(id: string): Promise<OnlineRoomState> {
  return api(`/api/online/rooms/${encodeURIComponent(id)}/resign`, {
    method: 'POST',
    headers: json,
    body: '{}',
  })
}

export function postOnlineRematch(id: string): Promise<OnlineRoomState> {
  return api(`/api/online/rooms/${encodeURIComponent(id)}/rematch`, {
    method: 'POST',
    headers: json,
    body: '{}',
  })
}
