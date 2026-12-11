/**
 * @module health
 * @platforms android,ios
 * @class A
 * @native-package com.strata.health
 * @native Health
 *
 * Portable health core. The Rust core owns availability/permission
 * snapshots (shared with contacts), permission-request parsing, and
 * health-record query/write JSON validation and filtering; native
 * shims talk to HealthKit / Health Connect. Return shapes follow the
 * legacy facade types (records resolve to a Record; the codemod's
 * `void` fallback for `writeRecordsAsync` is corrected here, and the
 * iOS twin's bare-array/empty-map stubs are documented divergences).
 * Note: there is no upstream `expo-health`; this LynxPo-original
 * surface is retained as-is.
 */
export interface HealthSpec {
  /** @thread js @async */
  isAvailableAsync(): Promise<boolean>;

  /** @thread js @async */
  permissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @async */
  requestPermissionsAsync(
    permissions: string,
  ): Promise<Record<string, unknown>>;

  /** @thread js @async */
  recordsAsync(options: string): Promise<Record<string, unknown>>;

  /** @thread js @async */
  writeRecordsAsync(records: string): Promise<Record<string, unknown>>;
}
