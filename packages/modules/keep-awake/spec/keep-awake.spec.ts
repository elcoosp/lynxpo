/**
 * @module keep-awake
 * @platforms android,ios
 * @native-package com.strata.keepawake
 * @class B
 *
 * Lifted from legacy types/index.d.ts. Review migration/keep-awake/report.json.
 */
export interface KeepAwakeModuleSpec {
  /** @thread js @sync */
  isActivated(): boolean;
  /** @thread js @async */
  activateAsync(): Promise<void>;
  /** @thread js @async */
  deactivateAsync(): Promise<void>;
  /** @thread js @async */
  isActivatedAsync(): Promise<boolean>;
}
