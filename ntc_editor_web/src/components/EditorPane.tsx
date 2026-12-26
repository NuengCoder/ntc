import { useEffect, useRef } from 'react'
import type { EditorTab } from '../types'
import { languageForPath } from '../ModeController'
import { monacoTheme, type Palette } from '../theme'
import monaco, { setupMonaco } from '../monacoSetup'

interface Props {
  tabs: EditorTab[]
  activePath: string | null
  readOnly: boolean
  palette: Palette
  wordWrap: boolean
  onChange: (path: string | null, content: string) => void
  onCursor: (line: number, column: number) => void
  onReady: (editor: monaco.editor.IStandaloneCodeEditor | null) => void
}

export default function EditorPane({
  tabs,
  activePath,
  readOnly,
  palette,
  wordWrap,
  onChange,
  onCursor,
  onReady,
}: Props) {
  const hostRef = useRef<HTMLDivElement | null>(null)
  const editorRef = useRef<monaco.editor.IStandaloneCodeEditor | null>(null)
  const modelsRef = useRef<Map<string, monaco.editor.ITextModel>>(new Map())
  const activeRef = useRef<string | null>(activePath)
  const tabsRef = useRef<EditorTab[]>(tabs)
  const onChangeRef = useRef(onChange)
  const onCursorRef = useRef(onCursor)
  const onReadyRef = useRef(onReady)
  const applyingRef = useRef(false)

  onChangeRef.current = onChange
  onCursorRef.current = onCursor
  onReadyRef.current = onReady
  tabsRef.current = tabs

  const tab = tabs.find((t) => t.path === activePath) || null
  const keyFor = (t: EditorTab | null) => (t ? t.path ?? '__welcome__' : '__none__')
  const langFor = (t: EditorTab | null) => (t ? languageForPath(t.path) : 'plaintext')

  useEffect(() => {
    setupMonaco()
    if (!hostRef.current) return
    monaco.editor.defineTheme('ntc', monacoTheme(palette))
    const editor = monaco.editor.create(hostRef.current, {
      value: '',
      language: 'plaintext',
      theme: 'ntc',
      automaticLayout: true,
      readOnly,
      minimap: { enabled: false },
      fontSize: 14,
      fontFamily: "'Cascadia Code', 'Fira Code', Consolas, 'Courier New', monospace",
      tabSize: 4,
      insertSpaces: true,
      smoothScrolling: true,
      cursorBlinking: 'blink',
      scrollBeyondLastLine: false,
      wordWrap: wordWrap ? 'on' : 'off',
      renderWhitespace: 'selection',
      fixedOverflowWidgets: true,
    })
    editorRef.current = editor
    onReadyRef.current(editor)

    const cursorSub = editor.onDidChangeCursorPosition((e) => {
      onCursorRef.current(e.position.lineNumber, e.position.column)
    })
    return () => {
      cursorSub.dispose()
      cursorSub.dispose()
      editor.dispose()
      editorRef.current = null
      onReadyRef.current(null)
      for (const m of modelsRef.current.values()) m.dispose()
      modelsRef.current.clear()
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  // Theme update
  useEffect(() => {
    setupMonaco()
    monaco.editor.defineTheme('ntc', monacoTheme(palette))
    monaco.editor.setTheme('ntc')
  }, [palette])

  // Read-only and word wrap updates
  useEffect(() => {
    const editor = editorRef.current
    if (!editor) return
    editor.updateOptions({ readOnly, wordWrap: wordWrap ? 'on' : 'off' })
  }, [readOnly, wordWrap])

  // Active tab / model sync
  useEffect(() => {
    const editor = editorRef.current
    if (!editor) return
    const t = tabs.find((x) => x.path === activePath) || null
    const key = keyFor(t)
    activeRef.current = key
    if (!t) {
      editor.setModel(null)
      return
    }
    let model = modelsRef.current.get(key)
    const language = langFor(t)
    if (!model || model.isDisposed()) {
      model = monaco.editor.createModel(t.content, language)
      modelsRef.current.set(key, model)
      model.onDidChangeContent(() => {
        if (applyingRef.current) return
        const currentKey = activeRef.current
        if (currentKey !== key) return
        const path = key === '__welcome__' ? null : key
        onChangeRef.current(path, model!.getValue())
      })
    } else {
      if (model.getLanguageId() !== language) {
        monaco.editor.setModelLanguage(model, language)
      }
      if (model.getValue() !== t.content) {
        applyingRef.current = true
        model.setValue(t.content)
        applyingRef.current = false
      }
    }
    if (editor.getModel() !== model) {
      editor.setModel(model)
      editor.focus()
    }
    editor.updateOptions({ readOnly })
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [activePath, tabs.length])

  // Keep content in sync when the same tab reloads (discard changes / reload)
  useEffect(() => {
    const editor = editorRef.current
    if (!editor) return
    const key = keyFor(tab)
    const model = modelsRef.current.get(key)
    if (!tab || !model) return
    if (model.getValue() !== tab.content) {
      applyingRef.current = true
      const pos = editor.getPosition()
      model.setValue(tab.content)
      if (pos) editor.setPosition(pos)
      applyingRef.current = false
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [tab?.content])

  // Open at saved cursor
  useEffect(() => {
    const editor = editorRef.current
    if (!editor || !tab?.cursor) return
    const model = editor.getModel()
    if (!model) return
    const lineCount = model.getLineCount()
    const line = Math.min(Math.max(1, tab.cursor.line), lineCount)
    const maxCol = model.getLineMaxColumn(line)
    editor.setPosition({ lineNumber: line, column: Math.min(Math.max(1, tab.cursor.column), maxCol) })
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [activePath])

  return <div className="editor-host" ref={hostRef} />
}
