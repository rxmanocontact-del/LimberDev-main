declare module 'virtual:limberdev-music' {
  export interface MusicTrack {
    id: 'background' | 'reggaeton'
    url: string
  }

  export const musicTracks: readonly MusicTrack[]
}
