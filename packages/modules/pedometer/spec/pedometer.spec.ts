/**
 * @module pedometer
 * @platforms android,ios
 * @class A
 * @native-package com.strata.pedometer
 *
 * Portable pedometer core (new in M8; no legacy twin — the surface
 * follows Expo SDK's Pedometer from expo-sensors). The Rust core owns
 * step-session aggregation over ISO ranges; native shims read
 * CMPedometer / step-counter sensors. Date arguments travel as ISO
 * strings (the spec grammar has no Date type). Android step access
 * requires `ACTIVITY_RECOGNITION` (frozen `docs/permissions/` data);
 * iOS CoreMotion prompts implicitly with no plist key.
 */
export interface PedometerSpec {
  /** @thread js @async */
  isAvailableAsync(): Promise<boolean>;

  /** @thread js @async @permission android:android.permission.ACTIVITY_RECOGNITION */
  getStepCountAsync(
    startDate: string,
    endDate: string,
  ): Promise<Record<string, unknown>>;

  /** @thread js @async @permission android:android.permission.ACTIVITY_RECOGNITION */
  getPermissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @async @permission android:android.permission.ACTIVITY_RECOGNITION */
  requestPermissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @sync */
  addListener(eventName: string): void;

  /** @thread js @sync */
  removeListeners(count: number): void;
}
