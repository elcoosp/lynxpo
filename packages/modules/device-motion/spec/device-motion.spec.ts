/**
 * @module device-motion
 * @platforms android,ios
 * @class A
 * @native-package com.strata.devicemotion
 *
 * Portable device-motion core (new in M8; no legacy twin — the
 * surface follows Expo SDK's DeviceMotion from expo-sensors). The
 * Rust core owns vector sanitization, magnitudes, quaternion
 * normalization, and pitch/roll derivation; native shims read fused
 * motion sensors.
 */
export interface DeviceMotionSpec {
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
