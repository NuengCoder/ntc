import { useCallback, useEffect, useRef, useState } from 'react'
import {
  getOnlineRoomState,
  leaveOnlineRoom,
  postOnlineMove,
  postOnlineRematch,
  postOnlineResign,
  postOnlineStart,
} from '../api'
import { playSfx } from '../sfx'
import type { OnlineRoomState, XoState } from '../types'
import BackButton from './BackButton'
import Board from './Board'

interface Props {
  roomId: string
  onBack(): void
  onSettings(): void
}

const MODE_LABEL = { simple: 'Simple XO', complex: 'Complex XO', scomplex: 'SComplex XO' } as const

export default function OnlineGameScreen({ roomId, onBack, onSettings }: Props) {
  const [data, setData] = useState<OnlineRoomState | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [copied, setCopied] = useState(false)

  const prevLen = useRef(0)
  const prevStatus = useRef('waiting')

  const ingest = useCallback((next: OnlineRoomState) => {
    const st = next.state
    if (st) {
      const added = Math.max(0, st.history.length - prevLen.current)
      for (let i = 0; i < added; i++) {
        window.setTimeout(() => playSfx('fill'), i * 140)
      }
      if (prevStatus.current === 'playing' && st.status === 'won') {
        if (st.winner === next.you?.seat) playSfx('win')
        else playSfx('lose')
      }
      prevLen.current = st.history.length
      prevStatus.current = st.status
    } else {
      prevLen.current = 0
      prevStatus.current = 'waiting'
    }
    setData(next)
  }, [])

  const refresh = useCallback(async () => {
    try {
      const next = await getOnlineRoomState(roomId)
      ingest(next)
      setError(null)
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Room unavailable')
    }
  }, [roomId, ingest])

  useEffect(() => {
    void refresh()
    const id = window.setInterval(() => void refresh(), 800)
    return () => window.clearInterval(id)
  }, [refresh])

  async function act(fn: () => Promise<OnlineRoomState>) {
    if (busy) return
    setBusy(true)
    setError(null)
    try {
      const next = await fn()
      ingest(next)
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Action failed')
    } finally {
      setBusy(false)
    }
  }

  async function onCell(x: number, y: number) {
    if (!data?.state || busy) return
    if (data.state.turn !== data.you?.seat) return
    await act(() => postOnlineMove(roomId, x, y))
  }

  async function onLeave() {
    try {
      await leaveOnlineRoom(roomId)
    } catch {
      /* ignore */
    }
    onBack()
  }

  async function copyLink() {
    try {
      await navigator.clipboard.writeText(window.location.href)
      setCopied(true)
      window.setTimeout(() => setCopied(false), 1500)
    } catch {
      /* clipboard unavailable */
    }
  }

  const st: XoState | null = data?.state ?? null
  const you = data?.you ?? null
  const isHost = data?.players.some((p) => p.host && p.seat === you?.seat) ?? false
  const myTurn = st?.status === 'playing' && st.turn === you?.seat
  const winner =
    st && st.winner !== null
      ? data?.players.find((p) => p.seat === st.winner) ?? null
      : null

  return (
    <div className="screen online-game">
      <div className="topbar">
        <BackButton onClick={() => void onLeave()} label="Leave room" />
        <div className="topbar-actions">
          <button type="button" className="btn btn-ghost" onClick={onSettings}>
            Settings
          </button>
        </div>
      </div>

      {!data ? (
        <div className="panel loading-panel">{error ?? 'Loading room…'}</div>
      ) : (
        <>
          <header className="game-head">
            <h1>
              {data.room.name}{' '}
              <span className="tag tag-mode">{MODE_LABEL[data.room.mode]}</span>
            </h1>
            <p className="muted">
              {data.players.length}/{data.room.max_players} players
              {st && ` · ${st.win_len} in a row wins`}
            </p>
          </header>

          <div className="seats">
            {data.players.map((p) => (
              <div
                key={p.seat}
                className={`seat-chip ${st && st.status === 'playing' && st.turn === p.seat ? 'active' : ''} ${st && st.winner === p.seat ? 'winner' : ''} ${!p.connected ? 'offline' : ''}`}
              >
                <span className={`seat-mark mark-text-${p.mark}`}>{p.mark}</span>
                <span className="seat-name">
                  {p.name}
                  {p.seat === you?.seat && ' (you)'}
                  {p.host && ' ★'}
                </span>
                {!p.connected && <span className="seat-dot" title="disconnected" />}
              </div>
            ))}
          </div>

          {st ? (
            <>
              <div className="board-stage">
                <Board state={st} onCell={onCell} disabled={!myTurn || busy} showCoords={data.room.mode !== 'simple'} />
              </div>
              <div className="status-line">
                {st.status === 'playing' && (
                  <>
                    {myTurn ? (
                      <strong className="your-turn">Your turn — place {you?.mark}</strong>
                    ) : (
                      <span>
                        Waiting for{' '}
                        <strong style={{ color: `var(--mark-${st.seats[st.turn]})` }}>
                          {st.seats[st.turn]}
                        </strong>{' '}
                        — {data.players.find((p) => p.seat === st.turn)?.name ?? 'player'}…
                      </span>
                    )}
                  </>
                )}
                {st.status === 'won' && (
                  <strong className={st.winner === you?.seat ? 'win-text' : 'lose-text'}>
                    {st.winner === you?.seat
                      ? '★ You win!'
                      : `${winner?.name ?? 'Player'} (${st.seats[st.winner ?? 0]}) wins`}
                  </strong>
                )}
                {st.status === 'draw' && <strong className="draw-text">Draw</strong>}
              </div>
              <div className="btn-row game-actions">
                {st.status === 'playing' && (
                  <button
                    type="button"
                    className="btn btn-secondary"
                    disabled={busy}
                    onClick={() => act(() => postOnlineResign(roomId))}
                  >
                    Resign
                  </button>
                )}
                {st.status !== 'playing' && isHost && (
                  <button
                    type="button"
                    className="btn btn-primary"
                    disabled={busy}
                    onClick={() => {
                      prevLen.current = 0
                      prevStatus.current = 'waiting'
                      void act(() => postOnlineRematch(roomId))
                    }}
                  >
                    Rematch
                  </button>
                )}
                <button type="button" className="btn btn-ghost" onClick={() => void copyLink()}>
                  {copied ? 'Link copied!' : 'Copy invite link'}
                </button>
              </div>
            </>
          ) : (
            <div className="panel waiting-panel">
              <h2>Waiting for players…</h2>
              <p className="muted">
                Share this page’s link so friends can join the room. The game starts when the host
                presses Start (at least 2 players).
              </p>
              <div className="btn-row">
                <button type="button" className="btn btn-ghost" onClick={() => void copyLink()}>
                  {copied ? 'Link copied!' : 'Copy invite link'}
                </button>
                {isHost ? (
                  <button
                    type="button"
                    className="btn btn-primary"
                    disabled={busy || data.players.length < 2}
                    onClick={() => {
                      prevLen.current = 0
                      prevStatus.current = 'waiting'
                      void act(() => postOnlineStart(roomId))
                    }}
                  >
                    Start game ({data.players.length}/{data.room.max_players})
                  </button>
                ) : (
                  <span className="muted">Waiting for the host to start…</span>
                )}
              </div>
            </div>
          )}

          {error && <div className="error-box">{error}</div>}
        </>
      )}
    </div>
  )
}
