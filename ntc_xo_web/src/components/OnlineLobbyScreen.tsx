import { useCallback, useEffect, useState } from 'react'
import {
  createOnlineRoom,
  getOnlineInfo,
  getOnlineMe,
  joinOnlineRoom,
  leaveOnlineRoom,
  listOnlineRooms,
  onlineLogin,
  onlineLogout,
  quickJoinOnline,
} from '../api'
import type { Mode, OnlineInfo, OnlineMe, OnlineRoomSummary } from '../types'
import BackButton from './BackButton'

interface Props {
  onBack(): void
  onSettings(): void
  onEnterRoom(id: string): void
}

const MODE_LABEL: Record<Mode, string> = {
  simple: 'Simple',
  complex: 'Complex',
  scomplex: 'SComplex',
}

export default function OnlineLobbyScreen({ onBack, onSettings, onEnterRoom }: Props) {
  const [info, setInfo] = useState<OnlineInfo | null>(null)
  const [infoError, setInfoError] = useState<string | null>(null)
  const [me, setMe] = useState<OnlineMe | null>(null)
  const [name, setName] = useState('')
  const [loginBusy, setLoginBusy] = useState(false)
  const [loginError, setLoginError] = useState<string | null>(null)

  const [rooms, setRooms] = useState<OnlineRoomSummary[]>([])
  const [roomsError, setRoomsError] = useState<string | null>(null)
  const [query, setQuery] = useState('')

  const [createOpen, setCreateOpen] = useState(false)
  const [createName, setCreateName] = useState('')
  const [createMode, setCreateMode] = useState<Mode>('complex')
  const [createMax, setCreateMax] = useState(2)
  const [createPassword, setCreatePassword] = useState('')
  const [createBusy, setCreateBusy] = useState(false)
  const [createError, setCreateError] = useState<string | null>(null)

  const [joinTarget, setJoinTarget] = useState<OnlineRoomSummary | null>(null)
  const [joinPassword, setJoinPassword] = useState('')
  const [joinError, setJoinError] = useState<string | null>(null)
  const [joinBusy, setJoinBusy] = useState(false)

  const [quickBusy, setQuickBusy] = useState(false)

  const refreshMe = useCallback(async () => {
    try {
      setMe(await getOnlineMe())
    } catch {
      /* ignore */
    }
  }, [])

  const refreshRooms = useCallback(async (q: string) => {
    try {
      const res = await listOnlineRooms(q)
      setRooms(res.rooms)
      setRoomsError(null)
    } catch (e) {
      setRoomsError(e instanceof Error ? e.message : 'Could not load rooms')
    }
  }, [])

  useEffect(() => {
    let live = true
    getOnlineInfo()
      .then((v) => live && setInfo(v))
      .catch((e) => live && setInfoError(e instanceof Error ? e.message : 'Online unavailable'))
    void refreshMe()
    return () => {
      live = false
    }
  }, [refreshMe])

  useEffect(() => {
    void refreshRooms(query)
    const id = window.setInterval(() => void refreshRooms(query), 3000)
    return () => window.clearInterval(id)
  }, [query, refreshRooms])

  async function doLogin() {
    const trimmed = name.trim()
    if (!trimmed) return
    setLoginBusy(true)
    setLoginError(null)
    try {
      await onlineLogin(trimmed)
      await refreshMe()
      await refreshRooms(query)
    } catch (e) {
      setLoginError(e instanceof Error ? e.message : 'Login failed')
    } finally {
      setLoginBusy(false)
    }
  }

  async function doLogout() {
    try {
      await onlineLogout()
    } catch {
      /* ignore */
    }
    setMe({ guest: null, room: null })
  }

  async function doCreate() {
    if (!createName.trim()) {
      setCreateError('Room name is required')
      return
    }
    setCreateBusy(true)
    setCreateError(null)
    try {
      const max = createMode === 'simple' ? 2 : createMax
      const res = await createOnlineRoom({
        name: createName.trim(),
        mode: createMode,
        max_players: max,
        password: createPassword.trim() || undefined,
      })
      setCreateOpen(false)
      onEnterRoom(res.room.id)
    } catch (e) {
      setCreateError(e instanceof Error ? e.message : 'Create failed')
    } finally {
      setCreateBusy(false)
    }
  }

  async function doJoin(room: OnlineRoomSummary, password?: string) {
    setJoinBusy(true)
    setJoinError(null)
    try {
      await joinOnlineRoom(room.id, password)
      setJoinTarget(null)
      setJoinPassword('')
      onEnterRoom(room.id)
    } catch (e) {
      setJoinError(e instanceof Error ? e.message : 'Join failed')
    } finally {
      setJoinBusy(false)
    }
  }

  async function doQuickJoin() {
    setQuickBusy(true)
    setRoomsError(null)
    try {
      const res = await quickJoinOnline()
      onEnterRoom(res.room.id)
    } catch (e) {
      setRoomsError(e instanceof Error ? e.message : 'No joinable room')
    } finally {
      setQuickBusy(false)
    }
  }

  async function resumeRoom() {
    if (!me?.room) return
    onEnterRoom(me.room.id)
  }

  return (
    <div className="screen online-lobby">
      <div className="topbar">
        <BackButton onClick={onBack} label="Menu" />
        <div className="topbar-actions">
          <button type="button" className="btn btn-ghost" onClick={onSettings}>
            Settings
          </button>
        </div>
      </div>

      <header className="game-head">
        <h1>
          Online XO <span className="grad">Lobby</span>
        </h1>
        <p className="muted">
          2–4 players · marks O, X, W, Z · Simple 2P = 3 · Complex/SComplex 2P = 5, 3P = 4, 4P = 3
        </p>
      </header>

      {infoError && <div className="error-box">{infoError} — start with `serve xo --online`.</div>}
      {info && !info.online && (
        <div className="error-box">Online mode is disabled. Start the server with `serve xo --online`.</div>
      )}

      {!me?.guest ? (
        <div className="panel login-panel">
          <h2>Choose a guest name</h2>
          <p className="muted">No account needed — your name is stored in a cookie on this browser.</p>
          <div className="inline-form">
            <input
              className="input"
              placeholder="Your name"
              maxLength={20}
              value={name}
              onChange={(e) => setName(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && void doLogin()}
            />
            <button type="button" className="btn btn-primary" disabled={loginBusy} onClick={() => void doLogin()}>
              {loginBusy ? 'Joining…' : 'Continue'}
            </button>
          </div>
          {loginError && <div className="error-box">{loginError}</div>}
        </div>
      ) : (
        <>
          <div className="panel lobby-bar">
            <div className="lobby-user">
              <span className="avatar">{me.guest.name.slice(0, 1).toUpperCase()}</span>
              <div>
                <strong>{me.guest.name}</strong>
                <div className="muted small">Guest player</div>
              </div>
            </div>
            <div className="btn-row">
              {me.room && (
                <button type="button" className="btn btn-secondary" onClick={() => void resumeRoom()}>
                  Rejoin “{me.room.name}”
                </button>
              )}
              <button
                type="button"
                className="btn btn-primary"
                onClick={() => {
                  setCreateError(null)
                  setCreateOpen(true)
                }}
              >
                + Create room
              </button>
              <button type="button" className="btn btn-secondary" disabled={quickBusy} onClick={() => void doQuickJoin()}>
                {quickBusy ? 'Searching…' : 'Quick join'}
              </button>
              <button type="button" className="btn btn-ghost" onClick={() => void doLogout()}>
                Change name
              </button>
            </div>
          </div>

          <div className="panel">
            <div className="rooms-head">
              <h2>Rooms</h2>
              <input
                className="input input-search"
                placeholder="Search rooms…"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
              />
            </div>
            {roomsError && <div className="error-box">{roomsError}</div>}
            {rooms.length === 0 && !roomsError && (
              <p className="muted">No rooms yet — create one and invite friends with the room link.</p>
            )}
            <div className="room-list">
              {rooms.map((r) => {
                const joinable = r.status === 'waiting' && r.players < r.max_players
                return (
                  <div className="room-card" key={r.id}>
                    <div className="room-main">
                      <strong>{r.name}</strong>
                      <div className="room-tags">
                        <span className={`tag tag-${r.mode}`}>{MODE_LABEL[r.mode]}</span>
                        <span className="tag">
                          {r.players}/{r.max_players} players
                        </span>
                        <span className={`tag status-${r.status}`}>{r.status}</span>
                        {r.has_password && <span className="tag">🔒 locked</span>}
                      </div>
                    </div>
                    <button
                      type="button"
                      className="btn btn-primary btn-sm"
                      disabled={!joinable}
                      onClick={() => {
                        if (r.has_password) {
                          setJoinTarget(r)
                          setJoinPassword('')
                          setJoinError(null)
                        } else {
                          void doJoin(r)
                        }
                      }}
                    >
                      {r.status === 'playing' ? 'In game' : r.players >= r.max_players ? 'Full' : 'Join'}
                    </button>
                  </div>
                )
              })}
            </div>
          </div>
        </>
      )}

      {createOpen && (
        <div className="modal-backdrop" onClick={() => setCreateOpen(false)}>
          <div className="modal panel" onClick={(e) => e.stopPropagation()}>
            <h2>Create room</h2>
            <label className="field">
              <span>Room name</span>
              <input
                className="input"
                maxLength={40}
                value={createName}
                onChange={(e) => setCreateName(e.target.value)}
              />
            </label>
            <label className="field">
              <span>Mode</span>
              <select
                className="input"
                value={createMode}
                onChange={(e) => {
                  const m = e.target.value as Mode
                  setCreateMode(m)
                  if (m === 'simple') setCreateMax(2)
                }}
              >
                <option value="simple">Simple XO — 3×3, 3 in a row (2 players)</option>
                <option value="complex">Complex XO — growing 5×5 (2–4 players)</option>
                <option value="scomplex">SComplex XO — planets + black holes (2–4 players)</option>
              </select>
            </label>
            <label className="field">
              <span>Max players</span>
              <select
                className="input"
                value={createMode === 'simple' ? 2 : createMax}
                disabled={createMode === 'simple'}
                onChange={(e) => setCreateMax(Number(e.target.value))}
              >
                {(createMode === 'simple' ? [2] : [2, 3, 4]).map((n) => (
                  <option key={n} value={n}>
                    {n} players
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Password (optional)</span>
              <input
                className="input"
                type="password"
                maxLength={64}
                value={createPassword}
                onChange={(e) => setCreatePassword(e.target.value)}
              />
            </label>
            {createError && <div className="error-box">{createError}</div>}
            <div className="btn-row modal-actions">
              <button type="button" className="btn btn-ghost" onClick={() => setCreateOpen(false)}>
                Cancel
              </button>
              <button type="button" className="btn btn-primary" disabled={createBusy} onClick={() => void doCreate()}>
                {createBusy ? 'Creating…' : 'Create'}
              </button>
            </div>
          </div>
        </div>
      )}

      {joinTarget && (
        <div className="modal-backdrop" onClick={() => setJoinTarget(null)}>
          <div className="modal panel" onClick={(e) => e.stopPropagation()}>
            <h2>Join “{joinTarget.name}”</h2>
            <label className="field">
              <span>Room password</span>
              <input
                className="input"
                type="password"
                value={joinPassword}
                onChange={(e) => setJoinPassword(e.target.value)}
                onKeyDown={(e) => e.key === 'Enter' && void doJoin(joinTarget, joinPassword)}
              />
            </label>
            {joinError && <div className="error-box">{joinError}</div>}
            <div className="btn-row modal-actions">
              <button type="button" className="btn btn-ghost" onClick={() => setJoinTarget(null)}>
                Cancel
              </button>
              <button
                type="button"
                className="btn btn-primary"
                disabled={joinBusy}
                onClick={() => void doJoin(joinTarget, joinPassword)}
              >
                {joinBusy ? 'Joining…' : 'Join'}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  )
}
