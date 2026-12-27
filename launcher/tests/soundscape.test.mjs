import assert from 'node:assert/strict'
import test from 'node:test'
import { registerHooks } from 'node:module'

registerHooks({
  resolve(specifier, context, next) {
    return next(specifier.startsWith('.') && !/\.[jt]s$/.test(specifier) ? specifier + '.ts' : specifier, context)
  },
})

test('launcher music yields to the game and respects volume and mute', async () => {
  const listeners = new Map()
  const storage = new Map()
  const slider = { value: '', addEventListener: (name, fn) => listeners.set('slider:' + name, fn) }
  const mute = { textContent: '', setAttribute() {}, addEventListener: (name, fn) => listeners.set('mute:' + name, fn) }
  globalThis.document = {
    querySelector: selector => selector === '#music-volume' ? slider : mute,
    addEventListener() {},
  }
  globalThis.window = { addEventListener() {} }
  globalThis.localStorage = { getItem: key => storage.get(key) ?? null, setItem: (key, value) => storage.set(key, value) }
  let track
  globalThis.Audio = class {
    constructor(src) { this.src = src; this.currentTime = 0; this.muted = false; track = this }
    play() { this.playing = true; return Promise.resolve() }
    pause() { this.playing = false }
  }
  const music = await import('../src/soundscape.ts')
  music.initializeMusic()
  assert.equal(track.src, '/music-background.mp3')
  assert.equal(track.loop, true)
  assert.equal(track.playing, true)
  assert.equal(track.volume, .3)
  track.currentTime = 42
  music.setGameRunning(true)
  assert.equal(track.playing, false)
  assert.equal(track.currentTime, 0)
  music.setGameRunning(false)
  assert.equal(track.playing, true)
  slider.value = '55'
  listeners.get('slider:input')()
  assert.equal(track.volume, .55)
  listeners.get('mute:click')()
  assert.equal(track.muted, true)
  assert.equal(track.playing, false)
  listeners.get('mute:click')()
  assert.equal(track.playing, true)
})
