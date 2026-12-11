/**
 * @module sharing
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.sharing
 * @native Sharing
 *
 * OS-API shim module (UIActivityViewController / ACTION_SEND intent).
 * `shareAsync` is a synchronous void command in the legacy facade
 * despite its name (codemod Promise lift corrected here); presenting
 * the share sheet runs on the main thread.
 */
export interface SharingSpec {
  /** @thread js @sync */
  isAvailable(): boolean;

  /** @thread main @sync */
  shareAsync(url: string): void;
}
