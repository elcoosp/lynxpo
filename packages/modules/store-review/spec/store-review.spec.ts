/**
 * @module store-review
 * @platforms android,ios
 * @native-package com.strata.storereview
 * @class B
 *
 * Lifted from legacy types/index.d.ts. Review migration/store-review/report.json.
 */
export interface StoreReviewModuleSpec {
  /** @thread js @sync */
  isAvailable(): boolean;
  /** @thread js @async */
  isAvailableAsync(): Promise<boolean>;
  /** @thread js @async */
  requestReviewAsync(): Promise<void>;
}
