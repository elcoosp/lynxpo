/**
 * @module audio
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.audio
 * @native Audio
 *
 * OS-API shim module (AVPlayer / MediaPlayer). Playback-only surface
 * (no recording), so no `@permission` annotation applies. `getStatus`
 * resolves to a record per the legacy facade typing.
 */
export interface AudioSpec {
  /** @thread js @sync */
  getStatus(): Record<string, unknown>;

  /** @thread js @sync */
  play(): void;

  /** @thread js @sync */
  pause(): void;

  /** @thread js @sync */
  setVolume(volume: number): void;

  /** @thread js @sync */
  setIsLooping(looping: boolean): void;
}
