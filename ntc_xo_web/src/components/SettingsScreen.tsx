import { useEffect, useState } from 'react'
import { getSettings, saveSettings } from '../api'
import { applySfxSettings, previewSfx } from '../sfx'
import type { SettingsMap } from '../types'
import BackButton from './BackButton'

interface Props {
  onBack(): void
  onSaved(settings: SettingsMap): void
}

function Toggle({ value, onChange }: { value: string; onChange(v: string): void }) {
  const on = value === 'on'
  return (
    <button
      type="button"
      className={`toggle ${on ? 'on' : ''}`}
      aria-pressed={on}
      onClick={() => onChange(on ? 'off' : 'on')}
    >
      <span className="toggle-knob" />
      <span className="toggle-label">{on ? 'On' : 'Off'}</span>
    </button>
  )
}

function Slider({
  value,
  min,
  max,
  onChange,
  onPreview,
}: {
  value: number
  min: number
  max: number
  onChange(v: number): void
  onPreview?(): void
}) {
  return (
    <div className="slider-row">
      <input
        type="range"
        min={min}
        max={max}
        value={value}
        onChange={(e) => onChange(Number(e.target.value))}
      />
      <span className="slider-val">{value}</span>
      {onPreview && (
        <button type="button" className="btn btn-ghost btn-sm" onClick={onPreview}>
          ▶ Preview
        </button>
      )}
    </div>
  )
}

export default function SettingsScreen({ onBack, onSaved }: Props) {
  const [s, setS] = useState<SettingsMap | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [saved, setSaved] = useState(false)
  const [busy, setBusy] = useState(false)

  useEffect(() => {
    let live = true
    getSettings()
      .then((v) => {
        if (live) {
          setS(v)
          applySfxSettings(v)
        }
      })
      .catch((e) => live && setError(e instanceof Error ? e.message : 'Could not load settings'))
    return () => {
      live = false
    }
  }, [])

  function set(key: string, value: string) {
    setSaved(false)
    setS((prev) => {
      const next = { ...(prev ?? {}), [key]: value }
      applySfxSettings(next)
      return next
    })
  }

  function num(key: string, fallback: number): number {
    const v = Number(s?.[key])
    return Number.isFinite(v) ? v : fallback
  }

  async function doSave() {
    if (!s) return
    setBusy(true)
    setError(null)
    try {
      const updated = await saveSettings(s)
      setS(updated)
      applySfxSettings(updated)
      onSaved(updated)
      setSaved(true)
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Save failed')
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="screen settings-screen">
      <div className="topbar">
        <BackButton onClick={onBack} label="Menu" />
      </div>
      <header className="game-head">
        <h1>
          Settings <span className="grad">XO</span>
        </h1>
        <p className="muted">Saved to xo.db and applied immediately.</p>
      </header>

      {!s ? (
        <div className="panel loading-panel">{error ?? 'Loading settings…'}</div>
      ) : (
        <div className="settings-grid">
          <section className="panel settings-card">
            <h2>Sound</h2>
            <label className="field">
              <span>Master volume</span>
              <Slider value={num('sfx.master', 80)} min={0} max={100} onChange={(v) => set('sfx.master', String(v))} />
            </label>
            <label className="field">
              <span>Placement sound (fill.wav)</span>
              <Slider
                value={num('sfx.fill', 80)}
                min={0}
                max={100}
                onChange={(v) => set('sfx.fill', String(v))}
                onPreview={() => previewSfx('fill', num('sfx.master', 80), num('sfx.fill', 80))}
              />
            </label>
            <label className="field">
              <span>Win sound (win.wav)</span>
              <Slider
                value={num('sfx.win', 80)}
                min={0}
                max={100}
                onChange={(v) => set('sfx.win', String(v))}
                onPreview={() => previewSfx('win', num('sfx.master', 80), num('sfx.win', 80))}
              />
            </label>
            <label className="field">
              <span>Lose sound (lose.wav)</span>
              <Slider
                value={num('sfx.lose', 80)}
                min={0}
                max={100}
                onChange={(v) => set('sfx.lose', String(v))}
                onPreview={() => previewSfx('lose', num('sfx.master', 80), num('sfx.lose', 80))}
              />
            </label>
            <p className="muted small">
              Offline PvP always plays win.wav when the game ends and never plays lose.wav.
            </p>
          </section>

          <section className="panel settings-card">
            <h2>Board</h2>
            <div className="field-row">
              <span>Highlight last move</span>
              <Toggle value={s['xo.highlight.last'] ?? 'on'} onChange={(v) => set('xo.highlight.last', v)} />
            </div>
            <div className="field-row">
              <span>Highlight winning line</span>
              <Toggle value={s['xo.highlight.win'] ?? 'on'} onChange={(v) => set('xo.highlight.win', v)} />
            </div>
            <div className="field-row">
              <span>Show grid lines</span>
              <Toggle value={s['xo.grid.lines'] ?? 'on'} onChange={(v) => set('xo.grid.lines', v)} />
            </div>
            <div className="field-row">
              <span>Animations</span>
              <Toggle value={s['xo.animations'] ?? 'on'} onChange={(v) => set('xo.animations', v)} />
            </div>
          </section>

          <section className="panel settings-card">
            <h2>Space</h2>
            <label className="field">
              <span>Star density</span>
              <select
                className="input"
                value={s['xo.stars.density'] ?? 'medium'}
                onChange={(e) => set('xo.stars.density', e.target.value)}
              >
                <option value="low">Low</option>
                <option value="medium">Medium</option>
                <option value="high">High</option>
              </select>
            </label>
          </section>

          <section className="panel settings-card">
            <h2>SComplex</h2>
            <label className="field">
              <span>Planet layers per cell (3–5)</span>
              <Slider
                value={num('xo.planet.layers', 4)}
                min={3}
                max={5}
                onChange={(v) => set('xo.planet.layers', String(v))}
              />
            </label>
            <label className="field">
              <span>Black hole density (%)</span>
              <Slider
                value={num('xo.blackhole.rate', 8)}
                min={0}
                max={25}
                onChange={(v) => set('xo.blackhole.rate', String(v))}
              />
            </label>
            <label className="field">
              <span>Planet obstacle density (%)</span>
              <Slider
                value={num('xo.planet.rate', 10)}
                min={0}
                max={30}
                onChange={(v) => set('xo.planet.rate', String(v))}
              />
            </label>
            <p className="muted small">
              Planets and black holes are both obstacles: no mark can be placed on them and
              they break any line passing through them.
            </p>
          </section>

          <section className="panel settings-card">
            <h2>Defaults</h2>
            <label className="field">
              <span>Default local mode</span>
              <select
                className="input"
                value={s['xo.default.mode'] ?? 'simple'}
                onChange={(e) => set('xo.default.mode', e.target.value)}
              >
                <option value="simple">Simple XO</option>
                <option value="complex">Complex XO</option>
                <option value="scomplex">SComplex XO</option>
              </select>
            </label>
            <label className="field">
              <span>Player O name</span>
              <input
                className="input"
                maxLength={20}
                value={s['xo.players.o'] ?? 'Player 1'}
                onChange={(e) => set('xo.players.o', e.target.value)}
              />
            </label>
            <label className="field">
              <span>Player X name</span>
              <input
                className="input"
                maxLength={20}
                value={s['xo.players.x'] ?? 'Player 2'}
                onChange={(e) => set('xo.players.x', e.target.value)}
              />
            </label>
          </section>
        </div>
      )}

      {error && <div className="error-box">{error}</div>}
      <div className="btn-row settings-actions">
        <button type="button" className="btn btn-primary" disabled={!s || busy} onClick={() => void doSave()}>
          {busy ? 'Saving…' : saved ? 'Saved ✓' : 'Save settings'}
        </button>
      </div>
    </div>
  )
}
