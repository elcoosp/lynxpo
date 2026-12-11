/**
 * @module app-integrity
 * @platforms android,ios
 * @class B
 * @native-package com.strata.appintegrity
 * @native AppIntegrity
 *
 * OS-API shim module (Play Integrity / App Attest). Thread/return
 * shapes follow the legacy facade: `isAvailableAsync` and
 * `codeHashAsync` are synchronous despite their names, while the
 * callback-style `integrityTokenAsync(options, cb)` resolves to a
 * Promise (the codemod's name-based lifts are corrected here).
 */
export interface AppIntegritySpec {
  /** @thread js @sync */
  isAvailableAsync(): boolean;

  /** @thread js @async */
  integrityTokenAsync(options: string): Promise<Record<string, unknown>>;

  /** @thread js @sync */
  codeHashAsync(): Record<string, unknown>;
}
