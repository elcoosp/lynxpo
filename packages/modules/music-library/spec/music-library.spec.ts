/**
 * @module music-library
 * @platforms android,ios
 * @class A
 * @native-package com.lynxpo.musiclibrary
 * @native MusicLibrary
 *
 * Portable music-library core. The Rust core owns album/song record
 * parsing, per-album song filtering, duration totals, and permission
 * snapshots (shared with contacts); native shims query the platform
 * media stores. Legacy `any` list returns resolve to typed record
 * arrays (the legacy facade already typed them as arrays; the codemod's
 * Record fallback is corrected here). Note: there is no upstream
 * `expo-music-library`; this LynxPo-original surface is retained as-is.
 */
export interface MusicLibrarySpec {
  /** @thread js @sync */
  getAlbums(): Array<Record<string, unknown>>;

  /** @thread js @sync */
  getSongs(albumId: string): Array<Record<string, unknown>>;

  /** @thread js @sync */
  requestPermissions(): Record<string, unknown>;

  /** @thread js @sync */
  getPermissions(): Record<string, unknown>;
}
