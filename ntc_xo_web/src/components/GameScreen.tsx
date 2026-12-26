import { useCallback, useEffect, useRef, useState } from 'react'
import {
  getXoState,
  newXoGame,
  postXoBotMove,
  postXoRematch,
  postXoResign,
  postXoUndo,
  postXoMove,
} from '../api'
import { playSfx } from '../sfx'
import type { Difficulty, GameKind, Mode, XoState } from '../types'
import BackButton from './BackButton'
import Board from './Board'

interface Props {
  mode: Mode
  kind: GameKind
  difficulty?: Difficulty
  onBack(): void
  onSettings(): void
}

const MODE_LABEL: Record<Mode, string> = {
  simple: 'Simple XO',
  complex: 'Complex XO',
  scomplex: 'SComplex XO',
}

const MODE_RULE: Record<Mode, string> = {
  simple: '3×3 · 3 in a row wins',
  complex: '5×5 grows on edge play · 5 in a row wins',
  scomplex: '5×5 grows on edge play · planets + black holes · 5 in a row wins',
}

function seatName(state: XoState, seat: number): string {
  return state.names?.[seat] || `Player ${seat + 1}`
}

export default function GameScreen({ mode, kind, difficulty = 'medium', onBack, onSettings }: Props) {
  const [state, setState] = useState<XoState | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [flash, setFlash] = useState<string | null>(null)

  const prevLen = useRef(0)
  const prevStatus = useRef<string>('playing')
  const kindRef = useRef(kind)
  kindRef.current = kind

  const ingest = useCallback((next: XoState, cue = true) => {
    if (cue) {
      const added = Math.max(0, next.history.length - prevLen.current)
      for (let i = 0; i < added; i++) {
        window.setTimeout(() => playSfx('fill'), i * 140)
      }
      if (prevStatus.current === 'playing' && next.status === 'won') {
        if (kindRef.current === 'pvp') {
          // Offline PvP always plays win.wav at game end (never lose.wav).
          playSfx('win')
        } else if (kindRef.current === 'bot') {
          playSfx(next.winner === 0 ? 'win' : 'lose')
        } else {
          playSfx('win')
        }
      }
    }
    prevLen.current = next.history.length
    prevStatus.current = next.status
    setState(next)
  }, [])

  const start = useCallback(
    async (cue: boolean) => {
      try {
        setError(null)
        const s = await newXoGame({ mode, kind, difficulty })
        prevLen.current = cue ? prevLen.current : s.history.length
        prevStatus.current = cue ? prevStatus.current : s.status
        ingest(s, cue)
      } catch (e) {
        setError(e instanceof Error ? e.message : 'Failed to start game')
      }
    },
    [mode, kind, difficulty, ingest],
  )

  useEffect(() => {
    prevLen.current = 0
    prevStatus.current = 'playing'
    void start(false)
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [mode, kind, difficulty])

  // Bot vs Bot: advance one bot move per tick while the game is running.
  useEffect(() => {
    if (kind !== 'bot-bot' || !state || state.status !== 'playing') return
    const id = window.setInterval(async () => {
      try {
        const s = await postXoBotMove()
        ingest(s)
      } catch {
        /* game likely finished / restarting */
      }
    }, 700)
    return () => window.clearInterval(id)
  }, [kind, state, ingest])

  async function act(fn: () => Promise<XoState>) {
    if (busy) return
    setBusy(true)
    setError(null)
    try {
      const s = await fn()
      ingest(s)
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Action failed')
    } finally {
      setBusy(false)
    }
  }

  async function onCell(x: number, y: number) {
    if (!state || busy || state.status !== 'playing') return
    if (kind === 'bot-bot') return
    if (kind === 'bot' && state.turn !== 0) return
    setBusy(true)
    setError(null)
    try {
      const s = await postXoMove(x, y)
      ingest(s)
    } catch (e) {
      const msg = e instanceof Error ? e.message : 'Invalid move'
      setError(msg)
      setFlash(msg)
      window.setTimeout(() => setFlash(null), 1200)
    } finally {
      setBusy(false)
    }
  }

  const humanTurn =
    state?.status === 'playing' &&
    (kind === 'pvp' || (kind === 'bot' && state.turn === 0))
  const winnerName =
    state && state.winner !== null ? `${seatName(state, state.winner)} (${state.seats[state.winner]})` : ''

  return (
    <div className="screen game-screen">
      <div className="topbar">
        <BackButton onClick={onBack} label="Menu" />
        <div className="topbar-actions">
          <button type="button" className="btn btn-ghost" onClick={onSettings}>
            Settings
          </button>
        </div>
      </div>

      <header className="game-head">
        <h1>{MODE_LABEL[mode]}</h1>
        <p className="muted">
          {MODE_RULE[mode]}
          {kind === 'bot' && ` · Bot: ${difficulty}`}
          {kind === 'bot-bot' && ' · Bot vs Bot'}
        </p>
      </header>

      {!state ? (
        <div className="panel loading-panel">Starting game…</div>
      ) : (
        <>
          <div className="seats">
            {state.seats.map((mark, i) => (
              <div
                key={mark}
                className={`seat-chip ${state.turn === i && state.status === 'playing' ? 'active' : ''} ${state.winner === i ? 'winner' : ''}`}
              >
                <span className={`seat-mark mark-text-${mark}`}>{mark}</span>
                <span className="seat-name">{seatName(state, i)}</span>
                {state.winner === i && <span className="seat-crown">★</span>}
              </div>
            ))}
          </div>

          <div className="board-stage">
            <Board
              state={state}
              onCell={onCell}
              disabled={!humanTurn || busy}
              showCoords={mode !== 'simple'}
            />
            {flash && <div className="board-flash">{flash}</div>}
          </div>

          <div className="status-line">
            {state.status === 'playing' && (
              <>
                Turn: <strong style={{ color: `var(--mark-${state.seats[state.turn]})` }}>
                  {state.seats[state.turn]}
                </strong>{' '}
                — {seatName(state, state.turn)}
                {kind === 'bot' && state.turn === 1 && ' (thinking…)'}
                {state.win_len > 0 && (
                  <span className="muted"> · {state.win_len} in a row wins</span>
                )}
              </>
            )}
            {state.status === 'won' && (
              <strong className="win-text">★ {winnerName} wins!</strong>
            )}
            {state.status === 'draw' && <strong className="draw-text">Draw — board full</strong>}
          </div>

          {error && <div className="error-box">{error}</div>}

          <div className="btn-row game-actions">
            {kind !== 'bot-bot' && (
              <button
                type="button"
                className="btn btn-secondary"
                disabled={busy || state.history.length === 0 || kind === 'bot' && state.status === 'won'}
                onClick={() => act(postXoUndo)}
              >
                Undo
              </button>
            )}
            {state.status === 'playing' && kind !== 'bot-bot' && (
              <button
                type="button"
                className="btn btn-secondary"
                disabled={busy}
                onClick={() => act(postXoResign)}
              >
                Resign
              </button>
            )}
            <button
              type="button"
              className="btn btn-primary"
              disabled={busy}
              onClick={() => {
                void postXoRematch()
                  .then((s) => {
                    prevLen.current = s.history.length
                    prevStatus.current = s.status
                    setState(s)
                  })
                  .catch((e) => setError(e instanceof Error ? e.message : 'Rematch failed'))
              }}
            >
              Rematch
            </button>
          </div>
        </>
      )}
    </div>
  )
}
