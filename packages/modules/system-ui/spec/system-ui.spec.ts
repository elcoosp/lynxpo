/**
 * @module system-ui
 * @platforms android,ios
 * @native-package com.strata.systemui
 * @class B
 * @native SystemUi
 *
 * Lifted from legacy types/index.d.ts. Review migration/system-ui/report.json.
 */
export interface SystemUiSpec {
  /** @thread main @sync */
  getBackgroundColor(): string;
  /** @thread main @sync */
  setBackgroundColor(color: string): void;
  /** @thread main @sync */
  setStatusBarBackgroundColor(color: string): void;
}
