import type { EditorTab } from '../types'

interface Props {
  tabs: EditorTab[]
  activePath: string | null
  onSelect: (path: string | null) => void
  onClose: (path: string | null) => void
}

export default function Tabs({ tabs, activePath, onSelect, onClose }: Props) {
  if (tabs.length === 0) return null
  return (
    <div className="tabs" role="tablist">
      {tabs.map((t) => {
        const active = t.path === activePath
        return (
          <div
            key={t.path ?? '__welcome__'}
            className={`tab ${active ? 'active' : ''} ${t.dirty ? 'dirty' : ''}`}
            role="tab"
            title={t.path ?? t.name}
            onClick={() => onSelect(t.path)}
            onAuxClick={(e) => {
              if (e.button === 1) onClose(t.path)
            }}
          >
            <span className="tab-dirty">{t.dirty ? '*' : ''}</span>
            <span className="tab-name">{t.name}</span>
            <button
              className="tab-close"
              title="Close tab"
              onClick={(e) => {
                e.stopPropagation()
                onClose(t.path)
              }}
            >
              ×
            </button>
          </div>
        )
      })}
    </div>
  )
}
