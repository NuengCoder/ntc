import { forwardRef, useEffect, useImperativeHandle, useRef, useState } from 'react'
import { Terminal } from '@xterm/xterm'
import { FitAddon } from '@xterm/addon-fit'
import '@xterm/xterm/css/xterm.css'
import { wsUrl } from '../api'
import type { Palette } from '../theme'

export interface TerminalHandle {
  send: (text: string) => void
  focus: () => void
  clear: () => void
  fit: () => void
}

interface Props {
  palette: Palette
  visible: boolean
  onStatus?: (msg: string) => void
}

const TerminalPanel = forwardRef<TerminalHandle, Props>(function TerminalPanel(
  { palette, visible, onStatus },
  ref,
) {
  const hostRef = useRef<HTMLDivElement | null>(null)
  const termRef = useRef<Terminal | null>(null)
  const fitRef = useRef<FitAddon | null>(null)
  const wsRef = useRef<WebSocket | null>(null)
  const [connected, setConnected] = useState(false)
  const [generation, setGeneration] = useState(0)
  const paletteRef = useRef(palette)
  paletteRef.current = palette

  useImperativeHandle(ref, () => ({
    send: (text: string) => {
      const ws = wsRef.current
      if (ws && ws.readyState === WebSocket.OPEN) {
        ws.send(JSON.stringify({ type: 'input', data: text }))
      } else {
        onStatus?.('Terminal is not connected')
      }
    },
    focus: () => termRef.current?.focus(),
    clear: () => termRef.current?.clear(),
    fit: () => {
      try {
        fitRef.current?.fit()
      } catch {
        /* hidden container */
      }
    },
  }))

  useEffect(() => {
    const host = hostRef.current
    if (!host) return
    const p = paletteRef.current
    const term = new Terminal({
      cursorBlink: true,
      fontSize: 13,
      fontFamily: "'Cascadia Code', 'Fira Code', Consolas, 'Courier New', monospace",
      scrollback: 5000,
      theme: {
        background: p.bgPanel,
        foreground: p.fg,
        cursor: p.accent,
        selectionBackground: p.selection,
        black: p.bg,
        red: p.error,
        green: p.success,
        yellow: p.warning,
        blue: p.syntax.type,
        magenta: p.syntax.keyword,
        cyan: p.accent,
        white: p.fg,
      },
    })
    const fit = new FitAddon()
    term.loadAddon(fit)
    term.open(host)
    termRef.current = term
    fitRef.current = fit
    try {
      fit.fit()
    } catch {
      /* ignore */
    }

    let closedByUser = false
    let reconnectTimer: number | undefined
    let disposed = false

    const connect = () => {
      if (disposed) return
      let ws: WebSocket
      try {
        ws = new WebSocket(wsUrl('/ws/term'))
      } catch {
        return
      }
      ws.binaryType = 'arraybuffer'
      wsRef.current = ws
      const decoder = new TextDecoder('utf-8')

      ws.onopen = () => {
        setConnected(true)
        try {
          fit.fit()
        } catch {
          /* ignore */
        }
        ws.send(JSON.stringify({ type: 'resize', cols: term.cols, rows: term.rows }))
        term.focus()
      }
      ws.onmessage = (ev) => {
        if (typeof ev.data === 'string') {
          try {
            const msg = JSON.parse(ev.data)
            if (msg.type === 'exit') {
              term.write(`\r\n\x1b[90m[process exited${msg.code !== undefined ? `: ${msg.code}` : ''}]\x1b[0m\r\n`)
            } else if (msg.type === 'error') {
              term.write(`\r\n\x1b[31m${msg.message}\x1b[0m\r\n`)
            }
          } catch {
            term.write(ev.data)
          }
        } else if (ev.data instanceof ArrayBuffer) {
          term.write(decoder.decode(new Uint8Array(ev.data), { stream: true }))
        }
      }
      ws.onclose = () => {
        if (wsRef.current === ws) {
          wsRef.current = null
          setConnected(false)
        }
        if (!closedByUser && !disposed) {
          reconnectTimer = window.setTimeout(() => {
            if (termRef.current === term) connect()
          }, 1500)
        }
      }
      ws.onerror = () => {
        /* onclose handles reconnect */
      }
    }

    const dataDisposable = term.onData((data) => {
      const ws = wsRef.current
      if (ws && ws.readyState === WebSocket.OPEN) {
        ws.send(JSON.stringify({ type: 'input', data }))
      }
    })
    const resizeDisposable = term.onResize(({ cols, rows }) => {
      const ws = wsRef.current
      if (ws && ws.readyState === WebSocket.OPEN) {
        ws.send(JSON.stringify({ type: 'resize', cols, rows }))
      }
    })

    const ro = new ResizeObserver(() => {
      try {
        fit.fit()
      } catch {
        /* ignore */
      }
    })
    ro.observe(host)

    connect()

    return () => {
      disposed = true
      closedByUser = true
      if (reconnectTimer) window.clearTimeout(reconnectTimer)
      ro.disconnect()
      dataDisposable.dispose()
      resizeDisposable.dispose()
      if (wsRef.current) {
        try {
          wsRef.current.close()
        } catch {
          /* ignore */
        }
        wsRef.current = null
      }
      term.dispose()
      if (termRef.current === term) termRef.current = null
      fitRef.current = null
      setConnected(false)
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [generation])

  // Theme updates
  useEffect(() => {
    const term = termRef.current
    if (!term) return
    const p = palette
    term.options.theme = {
      background: p.bgPanel,
      foreground: p.fg,
      cursor: p.accent,
      selectionBackground: p.selection,
      black: p.bg,
      red: p.error,
      green: p.success,
      yellow: p.warning,
      blue: p.syntax.type,
      magenta: p.syntax.keyword,
      cyan: p.accent,
      white: p.fg,
    }
  }, [palette])

  // Refit when shown
  useEffect(() => {
    if (visible) {
      const t = window.setTimeout(() => {
        try {
          fitRef.current?.fit()
        } catch {
          /* ignore */
        }
      }, 30)
      return () => window.clearTimeout(t)
    }
    return undefined
  }, [visible])

  return (
    <div className="terminal-panel">
      <div className="terminal-toolbar">
        <span className={`conn-dot ${connected ? 'on' : 'off'}`} />
        <span className="terminal-title">term — ntc shell</span>
        <span className="terminal-status">{connected ? 'connected' : 'connecting…'}</span>
        <button
          title="Restart terminal"
          onClick={() => {
            setGeneration((g) => g + 1)
          }}
        >
          ⟳ Restart
        </button>
        <button
          title="Clear terminal"
          onClick={() => {
            termRef.current?.clear()
            termRef.current?.focus()
          }}
        >
          Clear
        </button>
      </div>
      <div className="terminal-host" ref={hostRef} />
    </div>
  )
})

export default TerminalPanel
