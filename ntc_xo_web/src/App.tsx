import { useCallback, useEffect, useState } from 'react'
import { getSettings } from './api'
import { applySfxSettings } from './sfx'
import type { Difficulty, Mode, SettingsMap } from './types'
import GameScreen from './components/GameScreen'
import HelpScreen from './components/HelpScreen'
import LandingScreen from './components/LandingScreen'
import OnlineGameScreen from './components/OnlineGameScreen'
import OnlineLobbyScreen from './components/OnlineLobbyScreen'
import SettingsScreen from './components/SettingsScreen'

type Screen =
  | { name: 'menu' }
  | { name: 'game'; mode: Mode; kind: 'pvp' | 'bot' | 'bot-bot'; difficulty?: Difficulty }
  | { name: 'online' }
  | { name: 'online-game'; roomId: string }
  | { name: 'settings' }
  | { name: 'help' }

export default function App() {
  const [screen, setScreen] = useState<Screen>({ name: 'menu' })
  const [settings, setSettings] = useState<SettingsMap>({})
  const [returnTo, setReturnTo] = useState<Screen>({ name: 'menu' })

  useEffect(() => {
    let live = true
    getSettings()
      .then((v) => {
        if (live) {
          setSettings(v)
          applySfxSettings(v)
        }
      })
      .catch(() => {})
    return () => {
      live = false
    }
  }, [])

  useEffect(() => {
    const root = document.documentElement
    root.dataset.stars = settings['xo.stars.density'] ?? 'medium'
    root.dataset.animations = settings['xo.animations'] ?? 'on'
  }, [settings])

  const openSettings = useCallback(
    (from: Screen) => {
      setReturnTo(from)
      setScreen({ name: 'settings' })
    },
    [],
  )

  if (screen.name === 'game') {
    return (
      <GameScreen
        mode={screen.mode}
        kind={screen.kind}
        difficulty={screen.difficulty}
        onBack={() => setScreen({ name: 'menu' })}
        onSettings={() => openSettings(screen)}
      />
    )
  }
  if (screen.name === 'online') {
    return (
      <OnlineLobbyScreen
        onBack={() => setScreen({ name: 'menu' })}
        onSettings={() => openSettings(screen)}
        onEnterRoom={(roomId) => setScreen({ name: 'online-game', roomId })}
      />
    )
  }
  if (screen.name === 'online-game') {
    return (
      <OnlineGameScreen
        roomId={screen.roomId}
        onBack={() => setScreen({ name: 'online' })}
        onSettings={() => openSettings(screen)}
      />
    )
  }
  if (screen.name === 'settings') {
    return (
      <SettingsScreen
        onBack={() => setScreen(returnTo)}
        onSaved={(v) => setSettings(v)}
      />
    )
  }
  if (screen.name === 'help') {
    return <HelpScreen onBack={() => setScreen({ name: 'menu' })} />
  }
  return (
    <LandingScreen
      onPvp={(mode) => setScreen({ name: 'game', mode, kind: 'pvp' })}
      onBot={(difficulty, mode) => setScreen({ name: 'game', mode, kind: 'bot', difficulty })}
      onBotVsBot={(mode) => setScreen({ name: 'game', mode, kind: 'bot-bot' })}
      onOnline={() => setScreen({ name: 'online' })}
      onSettings={() => openSettings({ name: 'menu' })}
      onHelp={() => setScreen({ name: 'help' })}
    />
  )
}
