// Space palette shared by the board and the UI chrome.
export const theme = {
  bg: '#05050f',
  surface: '#0c0c1e',
  surface2: '#151530',
  accent: '#00d4ff',
  accent2: '#ff6ec7',
  accent3: '#ffd700',
  text: '#e0e0f0',
  text2: '#8888b0',
  border: '#2a2a5e',
  // Mark colours (O = cyan, X = pink, W = gold, Z = lime)
  marks: {
    O: '#00d4ff',
    X: '#ff6ec7',
    W: '#ffd700',
    Z: '#7dff8a',
  } as Record<string, string>,
  // SComplex planet palette (5 planet biomes)
  planets: [
    ['#2b6cff', '#7fb2ff', '#cfe0ff'],
    ['#ff5fa2', '#ff9ec7', '#ffd6e8'],
    ['#ffb347', '#ffd68a', '#fff1cc'],
    ['#39d98a', '#8ff0bd', '#d8ffe9'],
    ['#a56bff', '#c9a4ff', '#efe2ff'],
  ],
}
