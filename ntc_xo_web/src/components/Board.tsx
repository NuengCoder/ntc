import type { CSSProperties } from 'react'
import type { XoCell, XoState } from '../types'
import { theme } from '../theme'

interface Props {
  state: XoState
  onCell?: (x: number, y: number) => void
  disabled?: boolean
  showCoords?: boolean
}

function planetStyle(layers: number[] | undefined): CSSProperties | undefined {
  if (!layers || layers.length === 0) return undefined
  const stops: string[] = []
  const n = layers.length
  layers.forEach((ci, i) => {
    const pal = theme.planets[Math.abs(ci) % theme.planets.length]
    const color = pal[Math.min(pal.length - 1, i % pal.length)]
    const from = (i / n) * 100
    const to = ((i + 1) / n) * 100
    stops.push(`${color} ${from}% ${to}%`)
  })
  return {
    backgroundImage: `radial-gradient(circle at 30% 28%, rgba(255,255,255,0.55), rgba(255,255,255,0) 38%), conic-gradient(from 210deg at 50% 50%, ${stops.join(', ')})`,
  }
}

function cellClass(cell: XoCell, x: number, y: number, state: XoState): string {
  const cls = ['xo-cell']
  if (cell.black_hole) cls.push('black-hole')
  if (cell.planet && cell.planet.length > 0) cls.push('planet-cell', 'obstacle')
  if (cell.mark) cls.push(`mark-${cell.mark}`)
  if (state.last_move && state.last_move.x === x && state.last_move.y === y) cls.push('last-move')
  if (state.win_line && state.win_line.some(([wx, wy]) => wx === x && wy === y)) cls.push('win-cell')
  return cls.join(' ')
}

export default function Board({ state, onCell, disabled = false, showCoords = false }: Props) {
  const { width, height, cells } = state
  const clickable = !!onCell && !disabled && state.status === 'playing'
  const maxDim = Math.max(width, height)
  const cellPx = Math.max(38, Math.min(84, Math.floor(520 / maxDim)))

  return (
    <div
      className={`board-wrap ${state.mode} ${clickable ? 'clickable' : ''}`}
      style={{
        ['--cols' as string]: width,
        ['--rows' as string]: height,
        ['--cell' as string]: `${cellPx}px`,
      }}
    >
      <div className="xo-board" role="grid" aria-label={`${state.mode} xo board`}>
        {Array.from({ length: height }, (_, y) => (
          <div className="xo-row" role="row" key={y}>
            {Array.from({ length: width }, (_, x) => {
              const cell = cells[y]?.[x] ?? { mark: null, black_hole: false }
              const isPlanet = !!cell.planet && cell.planet.length > 0
              // Planets and black holes are both obstacles: no mark can be placed on them.
              const obstacle = cell.black_hole || isPlanet
              const playable = clickable && !cell.mark && !obstacle
              return (
                <button
                  type="button"
                  key={x}
                  role="gridcell"
                  className={`${cellClass(cell, x, y, state)} ${playable ? 'playable' : ''}`}
                  disabled={!playable}
                  aria-label={
                    cell.black_hole
                      ? `black hole obstacle ${x + 1},${y + 1}`
                      : isPlanet
                        ? `planet obstacle ${x + 1},${y + 1}`
                        : cell.mark
                          ? `${cell.mark} at ${x + 1},${y + 1}`
                          : `empty ${x + 1},${y + 1}`
                  }
                  onClick={() => playable && onCell?.(x, y)}
                >
                  {showCoords && (
                    <span className="cell-coord">
                      {x + 1},{y + 1}
                    </span>
                  )}
                  {cell.black_hole ? (
                    <span className="black-hole-core" aria-hidden="true" />
                  ) : cell.mark ? (
                    <span className="mark-glyph" style={{ color: theme.marks[cell.mark] }}>
                      {cell.mark}
                    </span>
                  ) : null}
                  {isPlanet && (
                    <span
                      className="planet-disc"
                      style={planetStyle(cell.planet)}
                      aria-hidden="true"
                    />
                  )}
                </button>
              )
            })}
          </div>
        ))}
      </div>
    </div>
  )
}
