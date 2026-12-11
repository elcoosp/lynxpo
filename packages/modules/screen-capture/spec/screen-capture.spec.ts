/**
 * @module screen-capture
 * @platforms android,ios
 * @class B
 * @native-package com.strata.screencapture
 * @native ScreenCapture
 *
 * OS-API shim module (secure-window flags / capture detection).
 * Despite their `Async` names, all methods are synchronous in the
 * legacy facade and both native twins, so they stay `@sync`
 * (codemod Promise lifts corrected here from facade evidence).
 */
export interface ScreenCaptureSpec {
  /** @thread js @sync */
  isAvailableAsync(): boolean;

  /** @thread js @sync */
  preventScreenCapture(): boolean;

  /** @thread js @sync */
  allowScreenCapture(): boolean;

  /** @thread js @sync */
  permissionsAsync(): Record<string, unknown>;

  /** @thread js @sync */
  requestPermissionsAsync(): Record<string, unknown>;
}
