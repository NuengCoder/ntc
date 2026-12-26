import * as monaco from 'monaco-editor'
import editorWorker from 'monaco-editor/esm/vs/editor/editor.worker?worker'
import jsonWorker from 'monaco-editor/esm/vs/language/json/json.worker?worker'
import cssWorker from 'monaco-editor/esm/vs/language/css/css.worker?worker'
import htmlWorker from 'monaco-editor/esm/vs/language/html/html.worker?worker'
import tsWorker from 'monaco-editor/esm/vs/language/typescript/ts.worker?worker'

;(self as unknown as { MonacoEnvironment: unknown }).MonacoEnvironment = {
  getWorker(_moduleId: string, label: string) {
    if (label === 'json') return new jsonWorker()
    if (label === 'css' || label === 'scss' || label === 'less') return new cssWorker()
    if (label === 'html' || label === 'handlebars' || label === 'razor') return new htmlWorker()
    if (label === 'typescript' || label === 'javascript') return new tsWorker()
    return new editorWorker()
  },
}

let registered = false

export function setupMonaco() {
  if (registered) return
  registered = true

  monaco.languages.register({ id: 'mql4' })
  monaco.languages.register({ id: 'mql5' })
  monaco.languages.register({ id: 'mql' })
  monaco.languages.register({ id: 'ntc' })

  const mqlConfig: monaco.languages.LanguageConfiguration = {
    comments: { lineComment: '//', blockComment: ['/*', '*/'] },
    brackets: [
      ['{', '}'],
      ['[', ']'],
      ['(', ')'],
    ],
    autoClosingPairs: [
      { open: '{', close: '}' },
      { open: '[', close: ']' },
      { open: '(', close: ')' },
      { open: '"', close: '"' },
      { open: "'", close: "'" },
    ],
  }
  monaco.languages.setLanguageConfiguration('mql4', mqlConfig)
  monaco.languages.setLanguageConfiguration('mql5', mqlConfig)
  monaco.languages.setLanguageConfiguration('mql', mqlConfig)
  monaco.languages.setLanguageConfiguration('ntc', mqlConfig)

  const mqlTokens: monaco.languages.IMonarchLanguage = {
    defaultToken: '',
    keywords: [
      'if', 'else', 'for', 'while', 'do', 'switch', 'case', 'default', 'break', 'continue',
      'return', 'class', 'struct', 'enum', 'public', 'private', 'protected', 'virtual',
      'const', 'static', 'extern', 'input', 'new', 'delete', 'this', 'operator',
    ],
    types: [
      'int', 'double', 'bool', 'string', 'color', 'datetime', 'char', 'uchar', 'short',
      'ushort', 'uint', 'long', 'ulong', 'float', 'void', 'true', 'false',
    ],
    tokenizer: {
      root: [
        [/\/\/.*$/, 'comment'],
        [/\/\*/, 'comment', '@comment'],
        [/"(?:[^"\\]|\\.)*"/, 'string'],
        [/'(?:[^'\\]|\\.)*'/, 'string'],
        [/\b\d+(\.\d+)?([eE][+-]?\d+)?\b/, 'number'],
        [
          /[A-Za-z_]\w*/,
          {
            cases: {
              '@keywords': 'keyword',
              '@types': 'type',
              '@default': 'identifier',
            },
          },
        ],
        [/[{}()\[\]]/, 'delimiter'],
        [/[=+\-*/%<>!&|^~?:]+/, 'operator'],
      ],
      comment: [
        [/[^/*]+/, 'comment'],
        [/\*\//, 'comment', '@pop'],
        [/[/*]/, 'comment'],
      ],
    },
  }
  monaco.languages.setMonarchTokensProvider('mql4', mqlTokens)
  monaco.languages.setMonarchTokensProvider('mql5', mqlTokens)
  monaco.languages.setMonarchTokensProvider('mql', mqlTokens)

  const ntcTokens: monaco.languages.IMonarchLanguage = {
    defaultToken: '',
    keywords: [
      'if', 'else', 'while', 'for', 'loop', 'func', 'return', 'break', 'continue', 'let',
      'set', 'true', 'false', 'and', 'or', 'not', 'in', 'then', 'end',
    ],
    tokenizer: {
      root: [
        [/#.*$/, 'comment'],
        [/\/\/.*$/, 'comment'],
        [/"(?:[^"\\]|\\.)*"/, 'string'],
        [/'(?:[^'\\]|\\.)*'/, 'string'],
        [/\b\d+(\.\d+)?\b/, 'number'],
        [/[A-Za-z_]\w*/, { cases: { '@keywords': 'keyword', '@default': 'identifier' } }],
        [/[{}()\[\]]/, 'delimiter'],
        [/[=+\-*/%<>!&|]+/, 'operator'],
      ],
    },
  }
  monaco.languages.setMonarchTokensProvider('ntc', ntcTokens)

  // Inno Setup (.iss): Pascal-like syntax with `//`, `{ }` and `(* *)`
  // comments plus `#` preprocessor directives.
  monaco.languages.register({ id: 'innosetup', extensions: ['.iss'], aliases: ['Inno Setup', 'innosetup'] })
  monaco.languages.setLanguageConfiguration('innosetup', {
    comments: { lineComment: '//', blockComment: ['(*', '*)'] },
    brackets: [
      ['{', '}'],
      ['[', ']'],
      ['(', ')'],
    ],
    autoClosingPairs: [
      { open: '{', close: '}' },
      { open: '[', close: ']' },
      { open: '(', close: ')' },
      { open: "'", close: "'" },
    ],
  })
  const innoTokens: monaco.languages.IMonarchLanguage = {
    defaultToken: '',
    keywords: [
      'and', 'array', 'begin', 'case', 'const', 'div', 'do', 'downto', 'else', 'end',
      'file', 'for', 'function', 'goto', 'if', 'in', 'label', 'mod', 'nil', 'not', 'of',
      'or', 'packed', 'procedure', 'program', 'record', 'repeat', 'set', 'shl', 'shr',
      'string', 'then', 'to', 'type', 'unit', 'until', 'uses', 'var', 'while', 'with',
    ],
    builtins: [
      'AppName', 'AppVersion', 'AppPublisher', 'AppPublisherURL', 'AppSupportURL',
      'AppUpdatesURL', 'AppId', 'AppCopyright', 'DefaultDirName', 'DefaultGroupName',
      'OutputDir', 'OutputBaseFilename', 'Compression', 'SolidCompression', 'SetupIconFile',
      'WizardImageFile', 'WizardSmallImageFile', 'LicenseFile', 'PrivilegesRequired',
      'ArchitecturesInstallIn64BitMode', 'ArchitecturesAllowed', 'MinVersion',
      'Source', 'DestDir', 'DestName', 'Excludes', 'Flags', 'Permissions', 'Name',
      'Description', 'GroupDescription', 'Components', 'Types', 'Check', 'Root', 'Subkey',
      'ValueType', 'ValueName', 'ValueData', 'Filename', 'Parameters', 'WorkingDir',
      'StatusMsg', 'RunOnceId', 'InitializeSetup', 'InitializeWizard', 'CurStepChanged',
      'ExpandConstant', 'GetEnv', 'FileExists', 'DirExists', 'IsWin64', 'IsAdmin',
      'Exec', 'ShellExec', 'CreateDir', 'RemoveDir', 'MsgBox', 'RegQueryStringValue',
      'RegWriteStringValue', 'RegDeleteKeyIfEmpty', 'RegDeleteValue', 'LoadStringFromFile',
      'SaveStringToFile', 'RenameFile', 'DeleteFile', 'CopyFile',
    ],
    tokenizer: {
      root: [
        [/\/\/.*$/, 'comment'],
        [/\{/, 'comment', '@braceComment'],
        [/\(\*/, 'comment', '@parenComment'],
        [/#[A-Za-z_]\w*/, 'metatag'],
        [/'(?:[^']|'')*'/, 'string'],
        [/"(?:[^"\\]|\\.)*"/, 'string'],
        [/\$[0-9A-Fa-f]+/, 'number'],
        [/\b\d+(\.\d+)?\b/, 'number'],
        [
          /[A-Za-z_]\w*/,
          { cases: { '@keywords': 'keyword', '@builtins': 'predefined', '@default': 'identifier' } },
        ],
        [/[{}()\[\]]/, 'delimiter'],
        [/[=+\-*/<>!&|^~]+/, 'operator'],
      ],
      braceComment: [
        [/[^}]+/, 'comment'],
        [/}/, 'comment', '@pop'],
      ],
      parenComment: [
        [/[^*]+/, 'comment'],
        [/\*\)/, 'comment', '@pop'],
        [/\*/, 'comment'],
      ],
    },
  }
  monaco.languages.setMonarchTokensProvider('innosetup', innoTokens)

  // Plain text documents (.txt, .log, .text): comments are language
  // specific, but strings and numbers still get the theme colors.
  monaco.languages.register({ id: 'txt', extensions: ['.txt', '.text', '.log'], aliases: ['Text', 'txt'] })
  const txtTokens: monaco.languages.IMonarchLanguage = {
    defaultToken: '',
    tokenizer: {
      root: [
        [/"(?:[^"\\]|\\.)*"/, 'string'],
        [/'(?:[^'\\]|\\.)*'/, 'string'],
        [/\b\d+(\.\d+)?\b/, 'number'],
        [/[{}()\[\]]/, 'delimiter'],
        [/[=+\-*/%<>!&|^~?:]+/, 'operator'],
      ],
    },
  }
  monaco.languages.setMonarchTokensProvider('txt', txtTokens)

  // Vim script (.vimrc, init.vim, ...).
  monaco.languages.register({ id: 'vim', extensions: ['.vim'], aliases: ['Vim', 'vim'] })
  monaco.languages.setLanguageConfiguration('vim', { comments: { lineComment: '"' } })
  const vimTokens: monaco.languages.IMonarchLanguage = {
    defaultToken: '',
    keywords: [
      'let', 'unlet', 'const', 'set', 'setlocal', 'setglobal', 'if', 'elseif', 'else',
      'endif', 'for', 'endfor', 'in', 'while', 'endwhile', 'break', 'continue', 'return',
      'function', 'endfunction', 'def', 'enddef', 'call', 'execute', 'exec', 'normal',
      'silent', 'try', 'catch', 'finally', 'endtry', 'throw', 'echo', 'echom', 'echomsg',
      'finish', 'source', 'runtime', 'autocmd', 'augroup', 'command', 'map', 'nmap',
      'vmap', 'imap', 'noremap', 'nnoremap', 'vnoremap', 'inoremap', 'cnoremap',
      'syntax', 'highlight', 'colorscheme', 'filetype', 'plugin', 'lua', 'python3',
      'vim9script', 'import', 'export', 'var', 'and', 'or', 'not', 'is', 'exists', 'eval',
    ],
    tokenizer: {
      root: [
        [/\s".*$/, 'comment'],
        [/"(?:[^"\\]|\\.)*"/, 'string'],
        [/'(?:[^']|'')*'/, 'string'],
        [/\b\d+(\.\d+)?\b/, 'number'],
        [
          /[A-Za-z_]\w*/,
          { cases: { '@keywords': 'keyword', '@default': 'identifier' } },
        ],
        [/[{}()\[\]]/, 'delimiter'],
        [/[=+\-*/<>!&|]+/, 'operator'],
      ],
    },
  }
  monaco.languages.setMonarchTokensProvider('vim', vimTokens)

  // Go module files (go.mod, go.sum).
  monaco.languages.register({ id: 'gomod', extensions: ['.mod', '.sum'], aliases: ['Go Mod', 'gomod'] })
  monaco.languages.setLanguageConfiguration('gomod', {
    comments: { lineComment: '//', blockComment: ['/*', '*/'] },
  })
  const goModTokens: monaco.languages.IMonarchLanguage = {
    defaultToken: '',
    tokenizer: {
      root: [
        [/\/\/.*$/, 'comment'],
        [/\/\*/, 'comment', '@comment'],
        [
          /\b(module|go|require|replace|exclude|retract|toolchain|tool|godebug|ignore)\b/,
          'keyword',
        ],
        [/"(?:[^"\\]|\\.)*"/, 'string'],
        [/`[^`]*`/, 'string'],
        [/\b\d+(\.\d+)*\b/, 'number'],
        [/[()]/, 'delimiter'],
      ],
      comment: [
        [/[^/*]+/, 'comment'],
        [/\*\//, 'comment', '@pop'],
        [/[/*]/, 'comment'],
      ],
    },
  }
  monaco.languages.setMonarchTokensProvider('gomod', goModTokens)
}

export default monaco
