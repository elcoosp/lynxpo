/**
 * @module location
 * @platforms android,ios
 * @class B
 * @native-package com.strata.location
 *
 * OS-API shim module (CLLocationManager / LocationManager). Permission
 * requirements are declared per-method via `@permission` from the frozen
 * `docs/permissions/` data (foreground location). Legacy `any` returns
 * resolve to records, per the legacy facade's own typings.
 */
export interface LocationModuleSpec {
  /** @thread js @sync */
  providerStatus(): Record<string, unknown>;

  /** @thread js @async @permission android:android.permission.ACCESS_FINE_LOCATION ios:NSLocationWhenInUseUsageDescription */
  permissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @sync @permission android:android.permission.ACCESS_FINE_LOCATION ios:NSLocationWhenInUseUsageDescription */
  requestPermission(): void;

  /** @thread js @async @permission android:android.permission.ACCESS_FINE_LOCATION ios:NSLocationWhenInUseUsageDescription */
  currentPositionAsync(): Promise<Record<string, unknown>>;
}
