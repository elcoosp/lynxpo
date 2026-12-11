/**
 * @module env-info
 * @platforms android,ios
 * @native-package com.strata.envinfo
 * @class B
 *
 * Lifted from legacy types/index.d.ts. Review migration/env-info/report.json.
 */
export interface EnvInfoModuleSpec {
  /** @thread js @sync */
  isRunningOnDevice(): boolean;
  /** @thread js @sync */
  installTime(): number;
  /** @thread js @sync */
  envInfo(): Record<string, unknown>;
}
