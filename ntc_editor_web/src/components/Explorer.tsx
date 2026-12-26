import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import type { ReactNode } from 'react'
import { api } from '../api'
import type { TreeNode } from '../types'

interface Props {
  root: string
  refreshKey: number
  onOpenFile: (path: string) => void
  onStatus: (msg: string, error?: boolean) => void
  promptInput: (title: string, initial?: string) => Promise<string | null>
  confirmAction: (title: string, message: string) => Promise<boolean>
}

type SortKey = 'name' | 'type' | 'size'

function joinPath(dir: string, name: string): string {
  if (!dir) return name
  return `${dir.replace(/[\\/]+$/, '')}/${name.replace(/^[\\/]+/, '')}`
}

export default function Explorer({
  root,
  refreshKey,
  onOpenFile,
  onStatus,
  promptInput,
  confirmAction,
}: Props) {
  const [expanded, setExpanded] = useState<Set<string>>(new Set())
  const [children, setChildren] = useState<Record<string, TreeNode[]>>({})
  const [selectedDir, setSelectedDir] = useState('')
  const [showHidden, setShowHidden] = useState(false)
  const [sortKey, setSortKey] = useState<SortKey>('name')
  const [loading, setLoading] = useState<Record<string, boolean>>({})
  const expandedRef = useRef(expanded)
  expandedRef.current = expanded

  const loadDir = useCallback(
    async (path: string) => {
      setLoading((l) => ({ ...l, [path]: true }))
      try {
        const res = await api.tree(path)
        setChildren((c) => ({ ...c, [path]: res.entries }))
      } catch (e) {
        onStatus(`Tree load failed: ${(e as Error).message}`, true)
      } finally {
        setLoading((l) => ({ ...l, [path]: false }))
      }
    },
    [onStatus],
  )

  const reloadAll = useCallback(async () => {
    const dirs = ['', ...Array.from(expandedRef.current)]
    await Promise.all(
      dirs.map(async (d) => {
        try {
          const res = await api.tree(d)
          setChildren((c) => ({ ...c, [d]: res.entries }))
        } catch {
          /* directory may have disappeared */
        }
      }),
    )
  }, [])

  useEffect(() => {
    setExpanded(new Set())
    setChildren({})
    setSelectedDir('')
    loadDir('')
  }, [root, refreshKey, loadDir])

  useEffect(() => {
    if (refreshKey > 0) void reloadAll()
  }, [refreshKey, reloadAll])

  const toggleDir = async (path: string) => {
    setSelectedDir(path)
    setExpanded((prev) => {
      const next = new Set(prev)
      if (next.has(path)) next.delete(path)
      else {
        next.add(path)
        void loadDir(path)
      }
      return next
    })
  }

  const refreshDir = async (path: string) => {
    await loadDir(path)
    if (path) await loadDir('')
  }

  const createEntry = async (kind: 'file' | 'dir') => {
    const initial = kind === 'file' ? 'untitled.txt' : 'new-folder'
    const name = await promptInput(
      `${kind === 'file' ? 'New file' : 'New folder'} in ${selectedDir || root || '.'}`,
      initial,
    )
    if (!name) return
    try {
      const target = joinPath(selectedDir, name.trim())
      await api.create(target, kind)
      onStatus(`Created ${target}`)
      if (selectedDir && !expandedRef.current.has(selectedDir)) {
        setExpanded((p) => new Set(p).add(selectedDir))
      }
      await refreshDir(selectedDir)
      if (kind === 'file') onOpenFile(target)
    } catch (e) {
      onStatus((e as Error).message, true)
    }
  }

  const createTemplate = async (kind: 'template_simple' | 'template_super') => {
    const name = await promptInput(
      `New ${kind === 'template_simple' ? 'template' : 'super template'} file in ${selectedDir || root || '.'}`,
      kind === 'template_simple' ? 'demo.py' : 'demo.mq4',
    )
    if (!name) return
    try {
      const target = joinPath(selectedDir, name.trim())
      await api.create(target, kind)
      onStatus(`Created template ${target}`)
      await refreshDir(selectedDir)
      onOpenFile(target)
    } catch (e) {
      onStatus((e as Error).message, true)
    }
  }

  const renameEntry = async (node: TreeNode) => {
    const newName = await promptInput(`Rename ${node.path}`, node.name)
    if (!newName || newName === node.name) return
    try {
      const parent = node.path.replace(/\\/g, '/').split('/').slice(0, -1).join('/')
      const target = joinPath(parent, newName.trim())
      await api.rename(node.path, target)
      onStatus(`Renamed to ${target}`)
      await refreshDir(parent)
    } catch (e) {
      onStatus((e as Error).message, true)
    }
  }

  const deleteEntry = async (node: TreeNode) => {
    const ok = await confirmAction(
      'Delete',
      `Delete ${node.is_dir ? 'folder' : 'file'} "${node.path}"?${node.is_dir ? ' This removes it recursively.' : ''}`,
    )
    if (!ok) return
    try {
      await api.remove(node.path)
      onStatus(`Deleted ${node.path}`)
      const parent = node.path.replace(/\\/g, '/').split('/').slice(0, -1).join('/')
      await refreshDir(parent)
    } catch (e) {
      onStatus((e as Error).message, true)
    }
  }

  const sorted = useCallback(
    (entries: TreeNode[] | undefined) => {
      if (!entries) return []
      const list = entries.filter((e) => showHidden || !e.hidden)
      list.sort((a, b) => {
        if (sortKey === 'size' && a.size !== b.size) return b.size - a.size
        if (sortKey === 'type' && a.is_dir !== b.is_dir) return a.is_dir ? -1 : 1
        if (a.is_dir !== b.is_dir) return a.is_dir ? -1 : 1
        return a.name.localeCompare(b.name, undefined, { sensitivity: 'base' })
      })
      return list
    },
    [showHidden, sortKey],
  )

  const renderEntries = (dir: string, depth: number): ReactNode[] => {
    const list = sorted(children[dir])
    const nodes: ReactNode[] = []
    for (const node of list) {
      const isOpen = expanded.has(node.path)
      const gitClass = node.git ? `git-${node.git}` : ''
      nodes.push(
        <div
          key={node.path}
          className={`tree-row ${selectedDir === node.path ? 'selected' : ''}`}
          style={{ paddingLeft: 8 + depth * 14 }}
          onClick={(e) => {
            e.stopPropagation()
            if (node.is_dir) void toggleDir(node.path)
            else {
              setSelectedDir(dir)
              onOpenFile(node.path)
            }
          }}
        >
          <span className="tree-caret">{node.is_dir ? (isOpen ? '-' : '+') : ' '}</span>
          <span className={`tree-icon ${node.is_dir ? 'dir' : 'file'}`}>
            {node.is_dir ? 'D' : '.'}
          </span>
          <span className={`tree-name ${node.ignored ? 'ignored' : ''}`}>{node.name}</span>
          {node.ignored && (
            <span className="tree-tag ignored-tag" title="Ignored by .gitignore">
              i
            </span>
          )}
          {node.git && <span className={`git-badge ${gitClass}`}>{node.git}</span>}
          <span className="tree-actions">
            <button
              title="Rename"
              onClick={(e) => {
                e.stopPropagation()
                void renameEntry(node)
              }}
            >
              Rnm
            </button>
            <button
              title="Delete"
              onClick={(e) => {
                e.stopPropagation()
                void deleteEntry(node)
              }}
            >
              Del
            </button>
          </span>
        </div>,
      )
      if (node.is_dir && isOpen) {
        nodes.push(...renderEntries(node.path, depth + 1))
      }
    }
    if (loading[dir] && !children[dir]) {
      nodes.push(
        <div key={`${dir}-loading`} className="tree-empty" style={{ paddingLeft: 20 + depth * 14 }}>
          loading…
        </div>,
      )
    }
    return nodes
  }

  const rootEntries = useMemo(() => sorted(children['']), [children, sorted])

  return (
    <div className="explorer">
      <div className="panel-header">
        <span>EXPLORER (nfe)</span>
        <div className="panel-actions">
          <button title="New file" onClick={() => void createEntry('file')}>
            +f
          </button>
          <button title="New folder" onClick={() => void createEntry('dir')}>
            +d
          </button>
        </div>
      </div>
      <div className="explorer-root" title={root}>
        <span className="root-label">{root}</span>
        <div className="explorer-tools">
          <button
            className={!showHidden ? 'active' : ''}
            title="Toggle hidden files"
            onClick={() => setShowHidden((s) => !s)}
          >
            H
          </button>
          <select
            title="Sort files"
            value={sortKey}
            onChange={(e) => setSortKey(e.target.value as SortKey)}
          >
            <option value="name">Name</option>
            <option value="type">Type</option>
            <option value="size">Size</option>
          </select>
          <button title="Refresh" onClick={() => void reloadAll()}>
            ⟳
          </button>
        </div>
      </div>
      <div className="explorer-templates">
        <button
          title="Create a new file from a simple template"
          onClick={() => void createTemplate('template_simple')}
        >
          Simple Template
        </button>
        <button
          title="Create a new file from a super template"
          onClick={() => void createTemplate('template_super')}
        >
          Super Template
        </button>
      </div>
      <div className="tree" onClick={() => setSelectedDir('')}>
        {rootEntries.length === 0 && !loading[''] && (
          <div className="tree-empty">empty folder</div>
        )}
        {renderEntries('', 0)}
      </div>
    </div>
  )
}
