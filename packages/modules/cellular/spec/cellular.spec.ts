/**
 * @module cellular
 * @platforms android,ios
 * @class B
 * @native-package com.strata.cellular
 *
 * OS-API shim module (TelephonyManager / CoreTelephony). Async getter
 * returns follow the legacy facade typings (`Promise<number>` /
 * `Promise<string>` — the codemod's Record fallbacks are corrected
 * here).
 */
export interface CellularModuleSpec {
  /** @thread js @sync */
  getCellularGeneration(): number;

  /** @thread js @sync */
  getIsoCountryCode(): string | null;

  /** @thread js @sync */
  getCarrierName(): string | null;

  /** @thread js @sync */
  getMobileCountryCode(): string | null;

  /** @thread js @sync */
  getMobileNetworkCode(): string | null;

  /** @thread js @async */
  getCellularGenerationAsync(): Promise<number>;

  /** @thread js @async */
  getIsoCountryCodeAsync(): Promise<string>;

  /** @thread js @async */
  getCarrierNameAsync(): Promise<string>;

  /** @thread js @async */
  getMobileCountryCodeAsync(): Promise<string>;

  /** @thread js @async */
  getMobileNetworkCodeAsync(): Promise<string>;
}
