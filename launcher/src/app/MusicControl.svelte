<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { t } from '../lib/i18n/index.svelte'
  import { musicTracks } from 'virtual:limberdev-music'

  let { pauseForGame }: { pauseForGame: boolean } = $props()

  let audio = $state<HTMLAudioElement>()
  let selected = $state(0)
  let volume = $state(50)
  let playing = $state(false)
  let expanded = $state(false)
  let volumeReady = false
  const volumeKey = 'limberdev.launcher.music.volume.v2'

  $effect(() => {
    if (pauseForGame) {
      audio?.pause()
      expanded = false
    }
  })

  $effect(() => {
    if (audio) audio.volume = volume / 100
    if (volumeReady) {
      try {
        window.localStorage.setItem(volumeKey, String(volume))
      } catch {
        // The live volume still works when storage is unavailable.
      }
    }
  })

  onMount(() => {
    try {
      const stored = window.localStorage.getItem(volumeKey)
      if (stored !== null) {
        const saved = Number(stored)
        if (Number.isFinite(saved) && saved >= 0 && saved <= 100) volume = saved
      }
    } catch {
      // Keep the default volume when storage is unavailable.
    }
    volumeReady = true
    if (audio) {
      audio.volume = volume / 100
      if (!pauseForGame) void start()
    }
    return () => audio?.pause()
  })

  async function start(): Promise<void> {
    if (!audio || pauseForGame) return
    try {
      await audio.play()
    } catch {
      playing = false
    }
  }

  function toggle(): void {
    if (!audio) return
    if (audio.paused) void start()
    else audio.pause()
  }

  async function selectTrack(index: number): Promise<void> {
    if (!audio || index < 0 || index >= musicTracks.length || index === selected) return
    const resume = !audio.paused && !pauseForGame
    audio.pause()
    selected = index
    await tick()
    audio.load()
    if (resume) await start()
  }

  async function nextTrack(): Promise<void> {
    if (musicTracks.length < 1) return
    selected = (selected + 1) % musicTracks.length
    await tick()
    if (!pauseForGame) await start()
  }
</script>

{#if musicTracks.length > 0}
  <div class="music-control" data-tauri-drag-region="false">
    <button
      type="button"
      class="link music-trigger"
      class:playing
      title={t('music.title')}
      aria-label={t('music.title')}
      aria-expanded={expanded}
      data-bar-popup={expanded ? '' : undefined}
      data-tauri-drag-region="false"
      onclick={() => (expanded = !expanded)}
    >
      ♫
    </button>
    {#if expanded}
      <section class="music-panel" role="group" aria-label={t('music.title')} data-tauri-drag-region="false">
        <label class="track-picker">
          <span>{t('music.track')}</span>
          <select value={selected} onchange={(event) => void selectTrack(Number(event.currentTarget.value))}>
            {#each musicTracks as track, index (track.url)}
              <option value={index}>{t(`music.${track.id}`)}</option>
            {/each}
          </select>
        </label>
        <div class="controls">
          <button
            type="button"
            class="transport"
            aria-label={t(playing ? 'music.pause' : 'music.play')}
            title={t(playing ? 'music.pause' : 'music.play')}
            onclick={toggle}
          >
            {playing ? 'Ⅱ' : '▶'}
          </button>
          <label class="volume">
            <span>{t('music.volume')}</span>
            <input type="range" min="0" max="100" step="1" bind:value={volume} />
            <output>{volume}%</output>
          </label>
        </div>
      </section>
    {/if}
    <audio
      bind:this={audio}
      src={musicTracks[selected]?.url}
      preload="none"
      onplay={() => (playing = true)}
      onpause={() => (playing = false)}
      onended={() => void nextTrack()}
    ></audio>
  </div>
{/if}

<style>
  .music-control {
    position: relative;
    flex: none;
    display: flex;
    align-items: center;
  }
  .music-trigger {
    min-width: 24px;
    padding: 4px 6px;
    font-size: 16px;
    line-height: 1;
  }
  .music-trigger.playing {
    color: var(--fg);
  }
  .music-panel {
    position: absolute;
    right: -8px;
    top: calc(100% + 11px);
    z-index: 30;
    width: 250px;
    padding: 12px;
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 12px;
    background: rgba(20, 15, 25, 0.97);
    box-shadow: 0 12px 34px rgba(0, 0, 0, 0.38);
    color: var(--fg);
    white-space: normal;
    backdrop-filter: blur(18px);
  }
  .track-picker {
    display: grid;
    gap: 6px;
    color: var(--mute);
    font-size: var(--fs-badge);
  }
  .track-picker select {
    min-width: 0;
    width: 100%;
    padding: 7px 8px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 7px;
    background: rgba(255, 255, 255, 0.07);
    color: var(--fg);
    font: inherit;
  }
  .track-picker option {
    background: #211a27;
    color: #fff;
  }
  .controls {
    display: flex;
    align-items: end;
    gap: 10px;
    margin-top: 10px;
  }
  .transport {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    flex: none;
    border-radius: 7px;
    background: rgba(255, 255, 255, 0.11);
    color: var(--fg);
    cursor: pointer;
  }
  .transport:hover,
  .transport:focus-visible {
    background: rgba(255, 255, 255, 0.18);
  }
  .volume {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
    gap: 4px 8px;
    min-width: 0;
    flex: 1;
    color: var(--mute);
    font-size: var(--fs-badge);
  }
  .volume input {
    width: 100%;
    min-width: 0;
    margin: 0;
    accent-color: var(--accent);
  }
  .volume output {
    color: var(--fg);
    font-variant-numeric: tabular-nums;
  }
</style>
