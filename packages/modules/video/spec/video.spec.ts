/**
 * @module video
 * @platforms android,ios
 * @class B
 * @native-package com.strata.video
 * @native Video
 *
 * OS-API shim module (AVPlayer / MediaPlayer video surface).
 * `getStatus` resolves to a record per the legacy facade typing.
 */
export interface VideoSpec {
  /** @thread js @sync */
  getStatus(): Record<string, unknown>;

  /** @thread js @sync */
  play(): void;

  /** @thread js @sync */
  pause(): void;

  /** @thread js @sync */
  setVolume(volume: number): void;

  /** @thread js @sync */
  setMuted(muted: boolean): void;
}
