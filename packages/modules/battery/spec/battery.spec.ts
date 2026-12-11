/**
 * @module battery
 * @platforms android,ios
 * @native-package com.lynxpo.battery
 * @class B
 *
 * Lifted from legacy types/index.d.ts. Review migration/battery/report.json.
 */
export interface BatteryModuleSpec {
  /** @thread js @sync */
  getBatteryLevel(): number;
  /** @thread js @sync */
  getBatteryState(): number;
  /** @thread js @sync */
  isLowPowerModeEnabled(): boolean;
  /** @thread js @sync */
  isBatteryOptimizationEnabled(): boolean;
}
