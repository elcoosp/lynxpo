/**
 * @module light-sensor
 * @platforms android,ios
 * @class A
 * @native-package com.lynxpo.lightsensor
 *
 * Portable light-sensor core (new in M8; no legacy twin — the surface
 * follows Expo SDK's LightSensor from expo-sensors). The Rust core
 * owns lux normalization and brightness bucketing; native shims read
 * ambient-light sensors.
 */
export interface LightSensorSpec {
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
