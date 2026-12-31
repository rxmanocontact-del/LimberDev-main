<script lang="ts">
  import limberdevBackground from '../assets/img/limberdev-neon-sunset-drive.png'
  import logo from '../assets/logo/limberdev-logo-full.svg?no-inline'
  import type { Page } from './routes'

  let {
    page,
    dim,
    introing,
  }: {
    page: Page
    /** The game is playing: the background is dimmed. */
    dim: boolean
    /** The logo reveal: the scene is seen through the logo's shape, which grows. */
    introing: boolean
  } = $props()
</script>

<div class="world" class:introing style:--logo-url="url({logo})">
  <div class="scene">
    <div
      class="bgv poster"
      class:dim={page === 'play' && dim}
      style:background-image="url({limberdevBackground})"
    ></div>
  </div>
  <div class="shade" class:play={page === 'play'}></div>
</div>

<style>
  .world {
    position: absolute;
    inset: 0;
    overflow: hidden;
  }
  .scene {
    position: absolute;
    inset: 0;
    overflow: hidden;
    view-transition-name: scene;
  }
  .bgv {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    background-size: cover;
    background-position: 58% 50%;
    transform: scale(1.04);
    filter: var(--scene-dim);
    transition: filter var(--dur-video-filter) ease;
  }
  /* While the game runs the video goes darker still (--video-dim is darker than --scene-dim on both counts). */
  .bgv.dim {
    filter: var(--video-dim);
  }
  /* Motion off (a run starts, reduced motion, the window idle): the dim changes at once, no 900 ms fade. */
  :global(:root[data-motion='off']) .bgv {
    transition: none;
  }
  .shade {
    position: absolute;
    inset: 0;
    pointer-events: none;
    view-transition-name: shade;
    background: var(--shade-page);
  }
  .shade.play {
    background: var(--shade-play);
  }

  /* The intro (INVENTORY 2.4): the world is cut out by the logo, which grows past the window; the scene settles. */
  .world.introing {
    z-index: 21;
    -webkit-mask: var(--logo-url) center / 360px no-repeat;
    mask: var(--logo-url) center / 360px no-repeat;
    animation: intro-reveal var(--dur-intro) var(--ease-io) forwards;
  }
  .world.introing .scene {
    animation: intro-settle var(--dur-intro-scene) var(--ease-out) forwards;
  }
  @keyframes intro-reveal {
    0%,
    28% {
      -webkit-mask-size: 360px;
      mask-size: 360px;
    }
    100% {
      -webkit-mask-size: 9000px;
      mask-size: 9000px;
    }
  }
  @keyframes intro-settle {
    0%,
    27% {
      transform: scale(1.45);
    }
    100% {
      transform: scale(1);
    }
  }
</style>
