/**
 * @module media-library
 * @platforms android,ios
 * @class A
 * @native-package com.strata.medialibrary
 *
 * Portable media-library core. The Rust core owns permission-status
 * normalization (shared with contacts), album grouping (title-keyed,
 * counts summed, first-seen order), and asset pagination summaries;
 * native shims query Photos / MediaStore. List returns resolve to
 * typed arrays (the legacy facade already typed them as arrays; the
 * codemod's Record fallback for `albumsAsync` is corrected here).
 */
export interface MediaLibraryModuleSpec {
  /** @thread js @async */
  permissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @sync */
  requestPermission(): void;

  /** @thread js @async */
  albumsAsync(): Promise<Array<Record<string, unknown>>>;

  /** @thread js @async */
  assetsAsync(): Promise<Record<string, unknown>>;
}
