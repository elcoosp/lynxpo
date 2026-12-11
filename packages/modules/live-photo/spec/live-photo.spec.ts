/**
 * @module live-photo
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.livephoto
 * @native LivePhoto
 *
 * OS-API shim module (PHLivePhoto / motion-photo surface). All three
 * methods are async booleans per the legacy types and facade typings.
 */
export interface LivePhotoSpec {
  /** @thread js @async */
  isAvailableAsync(): Promise<boolean>;

  /** @thread js @async */
  isLivePhotoAsync(path: string): Promise<boolean>;

  /** @thread js @async */
  saveLivePhotoAsync(video: string, photo: string): Promise<boolean>;
}
