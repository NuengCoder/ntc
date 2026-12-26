export type SfxName = 'fill' | 'win' | 'lose'

const vols: Record<SfxName, number> = { fill: 80, win: 80, lose: 80 }
let master = 80

/** Apply `sfx.*` values from `xo.db` settings. */
export function applySfxSettings(settings: Record<string, string>): void {
  const num = (key: string, fallback: number) => {
    const v = Number(settings[key])
    return Number.isFinite(v) ? Math.max(0, Math.min(100, v)) : fallback
  }
  master = num('sfx.master', master)
  vols.fill = num('sfx.fill', vols.fill)
  vols.win = num('sfx.win', vols.win)
  vols.lose = num('sfx.lose', vols.lose)
}

export function playSfx(name: SfxName): void {
  const volume = (master / 100) * (vols[name] / 100)
  if (volume <= 0.001) return
  try {
    const el = new Audio(`/sound/${name}.wav`)
    el.volume = Math.min(1, Math.max(0, volume))
    void el.play().catch(() => {})
  } catch {
    /* audio unavailable */
  }
}

/** Play a sound at an explicit volume (Settings preview buttons). */
export function previewSfx(name: SfxName, masterPct: number, soundPct: number): void {
  const volume = (Math.max(0, Math.min(100, masterPct)) / 100) * (Math.max(0, Math.min(100, soundPct)) / 100)
  if (volume <= 0.001) return
  try {
    const el = new Audio(`/sound/${name}.wav`)
    el.volume = Math.min(1, volume)
    void el.play().catch(() => {})
  } catch {
    /* audio unavailable */
  }
}
