/**
 * @module hinge
 * @platforms android,ios
 * @class A
 * @native-package com.lynxpo.hinge
 *
 * Portable hinge core (new in M8; no legacy twin — the surface
 * follows Expo SDK's Hinge for foldables). The Rust core owns
 * angle/status normalization (including the Android rule that
 * `closed` is never reported); native shims read Jetpack
 * WindowManager folding features / UIHingeInteraction.
 */
export interface HingeSpec {
  /** @thread js @sync */
  isAvailable(): boolean;

  /** @thread js @sync */
  getHinge(): Record<string, unknown> | null;

  /** @thread js @sync */
  addListener(eventName: string): void;

  /** @thread js @sync */
  removeListeners(count: number): void;
}
