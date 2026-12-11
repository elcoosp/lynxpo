/**
 * @module sensors
 * @platforms android,ios
 * @class B
 * @native-package com.strata.sensors
 *
 * OS-API shim module (CoreMotion / SensorManager). Readings are
 * `{x, y, z}` records (the legacy facade's `SensorReading`); sync
 * getters resolve to `null` when no reading is available (the
 * codemod dropped the nullable union — corrected here from the legacy
 * facade typings).
 */
export interface SensorsModuleSpec {
  /** @thread js @sync */
  getAccelerometer(): Record<string, unknown> | null;

  /** @thread js @sync */
  getGyroscope(): Record<string, unknown> | null;

  /** @thread js @sync */
  isAvailable(): boolean;

  /** @thread js @async */
  getAccelerometerAsync(): Promise<Record<string, unknown>>;

  /** @thread js @async */
  getGyroscopeAsync(): Promise<Record<string, unknown>>;

  /** @thread js @async */
  isAvailableAsync(): Promise<boolean>;
}
