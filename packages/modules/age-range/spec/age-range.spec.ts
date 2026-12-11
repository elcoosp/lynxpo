/**
 * @module age-range
 * @platforms android,ios
 * @class A
 * @native-package com.lynxpo.agerange
 *
 * Portable age-range core (new in M8; no legacy twin — the surface
 * follows Expo SDK's AgeRange over Play Age Signals / Declared Age
 * Range). The Rust core owns threshold validation (the platform
 * two-year spacing rule), response normalization, threshold checks,
 * and fake-signals payload validation; native shims run the OS flows.
 * Requests cross the bridge as JSON strings (house convention).
 */
export interface AgeRangeSpec {
  /** @thread js @async */
  requestAgeRangeAsync(options: string): Promise<Record<string, unknown>>;

  /** @thread js @async */
  requestAgeSignalsAccessAsync(): Promise<string | null>;

  /** @thread js @async */
  isEligibleForAgeFeaturesAsync(): Promise<boolean | null>;

  /** @thread js @async */
  getRequiredRegulatoryFeaturesAsync(): Promise<Array<string> | null>;

  /** @thread main @async */
  showSignificantUpdateAcknowledgmentAsync(
    updateDescription: string,
  ): Promise<void>;

  /** @thread js @sync */
  setFakeAgeSignals(fake: string): void;
}
