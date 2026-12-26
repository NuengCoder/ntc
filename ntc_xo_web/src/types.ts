export type Mode = 'simple' | 'complex' | 'scomplex'
export type Mark = 'O' | 'X' | 'W' | 'Z'
export type Difficulty = 'easy' | 'medium' | 'hard'
export type GameKind = 'pvp' | 'bot' | 'bot-bot'
export type GameStatus = 'playing' | 'won' | 'draw'

export interface XoCell {
  mark: Mark | null
  black_hole: boolean
  planet?: number[]
}

export interface XoMove {
  x: number
  y: number
  seat: number
  mark?: Mark
}

export interface XoState {
  mode: Mode
  width: number
  height: number
  win_len: number
  seats: Mark[]
  turn: number
  status: GameStatus
  winner: number | null
  win_line: [number, number][] | null
  last_move: { x: number; y: number; seat: number } | null
  cells: XoCell[][]
  history: XoMove[]
  seed: number
  blackhole_rate: number
  planet_rate?: number
  kind?: GameKind
  difficulty?: Difficulty
  bot_seat?: number | null
  names?: string[]
}

export type SettingsMap = Record<string, string>

export interface OnlineInfo {
  online: boolean
  max_rooms: number
}

export interface OnlineMe {
  guest: { name: string } | null
  room: { id: string; name: string } | null
}

export interface OnlinePlayer {
  name: string
  mark: Mark
  seat: number
  host: boolean
  connected: boolean
}

export interface OnlineRoomSummary {
  id: string
  name: string
  mode: Mode
  max_players: number
  players: number
  status: 'waiting' | 'playing' | 'finished'
  has_password: boolean
}

export interface OnlineRoomDetails {
  room: OnlineRoomSummary
  players: OnlinePlayer[]
  you: { seat: number; mark: Mark } | null
}

export interface OnlineRoomState {
  room: OnlineRoomSummary
  players: OnlinePlayer[]
  you: { seat: number; mark: Mark } | null
  state: XoState | null
}
