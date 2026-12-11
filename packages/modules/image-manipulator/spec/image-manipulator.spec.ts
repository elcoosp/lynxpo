/**
 * @module image-manipulator
 * @platforms android,ios
 * @class A
 * @native-package com.strata.imagemanipulator
 * @native ImageManipulator
 *
 * Portable image-manipulation planning core. The Rust core owns URI
 * availability rules and parsing/validation of the actions + save-options
 * JSON; native shims execute the validated plan with platform imaging
 * APIs. `manipulateAsync` is part of the intended surface (Android twin +
 * legacy hand-written facade) even though legacy `types/` omitted it and
 * the iOS twin never implemented it.
 */
export interface ImageManipulatorSpec {
  /** @thread js @async */
  manipulateAsync(
    uri: string,
    actions: string,
    saveOptions: string,
  ): Promise<Record<string, unknown>>;

  /** @thread js @async */
  isAvailableAsync(uri: string): Promise<boolean>;
}
