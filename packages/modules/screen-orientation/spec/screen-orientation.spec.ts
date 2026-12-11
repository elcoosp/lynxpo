/**
 * @module screen-orientation
 * @platforms android,ios
 * @class B
 * @native-package com.strata.screenorientation
 *
 * OS-API shim module (UIDevice orientation / ActivityInfo). Async
 * getter returns follow the legacy facade typings (`Promise<number>` /
 * `Promise<boolean>` — the codemod's `Promise<void>` fallbacks are
 * corrected here).
 */
export interface ScreenOrientationModuleSpec {
  /** @thread main @sync */
  getOrientation(): number;

  /** @thread main @sync */
  getOrientationLock(): number;

  /** @thread main @sync */
  supportsOrientationLock(): boolean;

  /** @thread main @async */
  getOrientationAsync(): Promise<number>;

  /** @thread main @async */
  getOrientationLockAsync(): Promise<number>;

  /** @thread js @async */
  lockAsync(orientation: number): Promise<void>;

  /** @thread js @async */
  unlockAsync(): Promise<void>;

  /** @thread js @async */
  lockPlatformAsync(orientation: number): Promise<void>;

  /** @thread main @async */
  supportsOrientationLockAsync(): Promise<boolean>;

  /** @thread js @sync */
  addListener(eventName: string): void;

  /** @thread js @sync */
  removeListeners(count: number): void;
}
