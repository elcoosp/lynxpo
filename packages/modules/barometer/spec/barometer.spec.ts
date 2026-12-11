/**
 * @module barometer
 * @platforms android,ios
 * @class A
 * @native-package com.lynxpo.barometer
 *
 * Portable barometer core (new in M8; no legacy twin — the surface
 * follows Expo SDK's Barometer from expo-sensors). The Rust core owns
 * pressure-unit normalization (iOS kPa → hPa) and relative-altitude
 * estimation; native shims read CMAltimeter / TYPE_PRESSURE and
 * manage listeners. Permission snapshots reuse the contacts core.
 */
export interface BarometerSpec {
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
