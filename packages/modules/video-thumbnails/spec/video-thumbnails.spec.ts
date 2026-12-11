/**
 * @module video-thumbnails
 * @platforms android,ios
 * @class B
 * @native-package com.strata.videothumbnails
 * @native VideoThumbnails
 *
 * OS-API shim module (AVAsset image generation / MediaMetadataRetriever).
 * Despite their `Async` names, both methods are synchronous in the
 * legacy facade and both native twins, so they stay `@sync` (codemod
 * Promise lifts corrected here from facade evidence).
 */
export interface VideoThumbnailsSpec {
  /** @thread js @sync */
  thumbnailAsync(source: string, options: string): Record<string, unknown>;

  /** @thread js @sync */
  isAvailableAsync(): boolean;
}
