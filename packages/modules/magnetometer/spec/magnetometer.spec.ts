/**
 * @module magnetometer
 * @platforms android,ios
 * @class A
 * @native-package com.lynxpo.magnetometer
 *
 * Portable magnetometer core (new in M8; no legacy twin — the surface
 * follows Expo SDK's Magnetometer from expo-sensors). The Rust core
 * owns µT normalization, field strength, and heading computation;
 * native shims read CMMagnetometer / TYPE_MAGNETIC_FIELD.
 */
export interface MagnetometerSpec {
  /** @thread js @async */
  isAvailableAsync(): Promise<boolean>;

  /** @thread js @async */
  getPermissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @async */
  requestPermissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @sync */
  addListener(eventName: string): void;

  /** @thread js @sync */
  removeListeners(count: number): void;
}
