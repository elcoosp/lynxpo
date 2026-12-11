/**
 * @module brightness
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.brightness
 *
 * OS-API shim module (UIScreen / Settings.System). Async getter
 * returns follow the legacy facade typings (`Promise<string>` for the
 * brightness reads — the codemod's Record fallback is corrected here).
 */
export interface BrightnessModuleSpec {
  /** @thread js @sync */
  getBrightness(): number;

  /** @thread js @sync */
  getSystemBrightness(): number;

  /** @thread js @sync */
  isUsingSystemBrightness(): boolean;

  /** @thread js @sync */
  getSystemBrightnessMode(): number;

  /** @thread js @async */
  getBrightnessAsync(): Promise<string>;

  /** @thread js @async */
  setBrightnessAsync(value: number): Promise<void>;

  /** @thread js @async */
  getSystemBrightnessAsync(): Promise<string>;

  /** @thread js @async */
  isUsingSystemBrightnessAsync(): Promise<boolean>;

  /** @thread js @async */
  getSystemBrightnessModeAsync(): Promise<number>;

  /** @thread js @sync */
  addListener(eventName: string): void;

  /** @thread js @sync */
  removeListeners(count: number): void;
}
