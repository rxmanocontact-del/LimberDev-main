import { t } from './i18n'

// The bundled track belongs to the launcher and yields to the game.
let audio: HTMLAudioElement | undefined
let gameRunning = false
let initialized = false
const volumeKey = 'limberdev.launcher.music-volume'
const muteKey = 'limberdev.launcher.music-muted'

function readPreference(key: string): string | null {
  try { return localStorage.getItem(key) } catch { return null }
}
function savePreference(key: string, value: string): void {
  try { localStorage.setItem(key, value) } catch { /* storage may be unavailable */ }
}
function play(): void {
  if (!audio || gameRunning || audio.muted || audio.volume === 0) return
  void audio.play().catch(() => {
    // Some webviews require a user gesture. Retry on the next interaction.
  })
}

export function setGameRunning(running: boolean): void {
  if (gameRunning === running) return
  gameRunning = running
  if (!audio) return
  if (running) {
    audio.pause()
    audio.currentTime = 0
  } else {
    play()
  }
}

export function musicControl(): string {
  return `<details class="music-control">
    <summary title="${t('Launcher music')}" aria-label="${t('Launcher music')}">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path d="M3 9v6h4l5 4V5L7 9H3Zm13-1a6 6 0 0 1 0 8m3-11a10 10 0 0 1 0 14"/>
      </svg>
    </summary>
    <div class="music-panel">
      <label>${t('Music volume')} <input id="music-volume" type="range" min="0" max="100" step="1"></label>
      <button id="music-mute" type="button"></button>
    </div>
  </details>`
}

export function initializeMusic(): void {
  if (initialized) return
  initialized = true
  audio = new Audio('/music-background.mp3')
  audio.loop = true
  const stored = readPreference(volumeKey)
  const volume = stored === null ? 30 : Number(stored)
  audio.volume = Number.isFinite(volume) ? Math.max(0, Math.min(100, volume)) / 100 : .3
  audio.muted = readPreference(muteKey) === 'true'
  const slider = document.querySelector<HTMLInputElement>('#music-volume')
  const mute = document.querySelector<HTMLButtonElement>('#music-mute')
  const update = () => {
    if (!audio) return
    if (slider) slider.value = String(Math.round(audio.volume * 100))
    if (mute) {
      mute.textContent = audio.muted ? t('Unmute') : t('Mute')
      mute.setAttribute('aria-pressed', String(audio.muted))
    }
  }
  slider?.addEventListener('input', () => {
    if (!audio) return
    audio.volume = Number(slider.value) / 100
    savePreference(volumeKey, slider.value)
    update()
    if (audio.volume === 0) audio.pause()
    else play()
  })
  mute?.addEventListener('click', () => {
    if (!audio) return
    audio.muted = !audio.muted
    savePreference(muteKey, String(audio.muted))
    if (audio.muted) audio.pause()
    else play()
    update()
  })
  document.addEventListener('pointerdown', play, { passive: true })
  document.addEventListener('keydown', play)
  window.addEventListener('pagehide', () => audio?.pause())
  update()
  play()
}
