import { readFileSync } from 'node:fs'
import { basename } from 'node:path'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import { svelteTesting } from '@testing-library/svelte/vite'
import { defineConfig } from 'vitest/config'
import type { Plugin } from 'vite'

const MUSIC_MODULE_ID = '\0virtual:limberdev-music'

/** Embed the player's own local tracks in the built launcher without keeping audio binaries in the source tree. */
function localMusic(): Plugin {
  return {
    name: 'limberdev-local-music',
    resolveId(id) {
      return id === 'virtual:limberdev-music' ? MUSIC_MODULE_ID : null
    },
    load(id) {
      if (id !== MUSIC_MODULE_ID) return null
      const inputs = [
        { id: 'background', path: process.env.LIMBERDEV_LAUNCHER_MUSIC_1 },
        { id: 'reggaeton', path: process.env.LIMBERDEV_LAUNCHER_MUSIC_2 },
      ].filter((item): item is { id: 'background' | 'reggaeton'; path: string } => Boolean(item.path))
      const tracks = inputs.map(({ id, path }) => {
        const reference = this.emitFile({ type: 'asset', name: basename(path), source: readFileSync(path) })
        return `{ id: ${JSON.stringify(id)}, url: import.meta.ROLLUP_FILE_URL_${reference} }`
      })
      return `export const musicTracks = [${tracks.join(',')}]`
    },
  }
}

export default defineConfig({
  plugins: [localMusic(), svelte(), svelteTesting()],
  // The Rust side is not the dev server's business: a cargo build writing src-tauri/target made the watcher crash.
  server: { host: '127.0.0.1', port: 1420, strictPort: true, watch: { ignored: ['**/src-tauri/**'] } },
  clearScreen: false,
  test: {
    environment: 'jsdom',
    setupFiles: ['./vitest-setup.ts'],
    include: ['src/**/*.test.ts', 'scripts/**/*.test.ts'],
  },
  resolve: process.env.VITEST ? { conditions: ['browser'] } : undefined,
})
