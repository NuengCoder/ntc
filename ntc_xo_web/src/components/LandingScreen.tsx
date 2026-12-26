import { useState } from 'react'
import type { Difficulty, Mode } from '../types'

interface Props {
  onPvp(mode: Mode): void
  onBot(difficulty: Difficulty, mode: Mode): void
  onBotVsBot(mode: Mode): void
  onOnline(): void
  onSettings(): void
  onHelp(): void
}

const PVP_MODES: { mode: Mode; title: string; sub: string; icon: string }[] = [
  { mode: 'simple', title: 'Simple XO', sub: '3×3 grid · 3 in a row', icon: '◯✕' },
  { mode: 'complex', title: 'Complex XO', sub: '5×5 growing grid · 5 in a row', icon: '✧' },
  { mode: 'scomplex', title: 'SComplex XO', sub: 'Planets · black holes · 5 in a row', icon: '🪐' },
]

const MODE_TABS: { mode: Mode; label: string }[] = [
  { mode: 'simple', label: 'Simple' },
  { mode: 'complex', label: 'Complex' },
  { mode: 'scomplex', label: 'SComplex' },
]

function HeroBoard() {
  const cells = ['O', '', 'X', '', 'O', 'X', 'X', 'O', 'W']
  return (
    <div className="hero-board" aria-hidden="true">
      {cells.map((m, i) => (
        <div key={i} className={`hero-cell ${m ? `hero-mark-${m}` : ''}`}>
          {m}
        </div>
      ))}
    </div>
  )
}

function ModeTabs({ value, onChange }: { value: Mode; onChange(m: Mode): void }) {
  return (
    <div className="mode-tabs" role="tablist" aria-label="Board mode">
      {MODE_TABS.map((t) => (
        <button
          key={t.mode}
          type="button"
          role="tab"
          aria-selected={value === t.mode}
          className={`mode-tab ${value === t.mode ? 'active' : ''}`}
          onClick={() => onChange(t.mode)}
        >
          {t.label}
        </button>
      ))}
    </div>
  )
}

export default function LandingScreen({
  onPvp,
  onBot,
  onBotVsBot,
  onOnline,
  onSettings,
  onHelp,
}: Props) {
  const [botMode, setBotMode] = useState<Mode>('simple')
  const [bbMode, setBbMode] = useState<Mode>('simple')

  return (
    <div className="screen landing">
      <header className="hero">
        <div className="hero-copy">
          <p className="eyebrow">ntc serve xo</p>
          <h1>
            XO <span className="grad">in deep space</span>
          </h1>
          <p className="hero-sub">
            Classic 3×3, expanding star grids, layered planets and black holes — hotseat, bots
            and online rooms for up to 4 players.
          </p>
        </div>
        <HeroBoard />
      </header>

      <section className="menu-section">
        <h2>Player vs Player</h2>
        <div className="mode-grid">
          {PVP_MODES.map((m) => (
            <button
              key={m.mode}
              type="button"
              className="mode-card"
              onClick={() => onPvp(m.mode)}
            >
              <span className="mode-icon" aria-hidden="true">
                {m.icon}
              </span>
              <span className="mode-title">{m.title}</span>
              <span className="mode-sub">{m.sub}</span>
            </button>
          ))}
        </div>
      </section>

      <section className="menu-section">
        <h2>Player vs Bot</h2>
        <div className="bot-panel panel">
          <div className="bot-row">
            <span className="bot-label">Board</span>
            <ModeTabs value={botMode} onChange={setBotMode} />
          </div>
          <div className="bot-row">
            <span className="bot-label">Difficulty</span>
            <div className="btn-row">
              {(['easy', 'medium', 'hard'] as Difficulty[]).map((d) => (
                <button
                  key={d}
                  type="button"
                  className="btn btn-secondary"
                  onClick={() => onBot(d, botMode)}
                >
                  {d[0].toUpperCase() + d.slice(1)}
                </button>
              ))}
            </div>
          </div>
          <p className="muted small bot-hint">
            Easy plays loosely, Medium searches 2 plies, Hard solves Simple XO exactly and
            searches 5 plies on the expanding boards.
          </p>
        </div>
      </section>

      <section className="menu-section">
        <h2>Bot vs Bot</h2>
        <div className="bot-panel panel">
          <div className="bot-row">
            <span className="bot-label">Board</span>
            <ModeTabs value={bbMode} onChange={setBbMode} />
            <button
              type="button"
              className="btn btn-secondary"
              onClick={() => onBotVsBot(bbMode)}
            >
              Watch Bot vs Bot
            </button>
          </div>
        </div>
      </section>

      <section className="menu-section">
        <h2>More</h2>
        <div className="btn-row">
          <button type="button" className="btn btn-primary" onClick={onOnline}>
            Online XO
          </button>
          <button type="button" className="btn btn-ghost" onClick={onSettings}>
            Settings XO
          </button>
          <button type="button" className="btn btn-ghost" onClick={onHelp}>
            Help XO
          </button>
        </div>
      </section>
    </div>
  )
}
