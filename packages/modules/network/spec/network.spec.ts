/**
 * @module network
 * @platforms android,ios
 * @native-package com.lynxpo.network
 * @class B
 *
 * Lifted from legacy types/index.d.ts. Review migration/network/report.json.
 */
export interface NetworkModuleSpec {
  /** @thread js @sync */
  getIpAddress(): string | null;
  /** @thread js @sync */
  getNetworkState(): Record<string, unknown>;
  /** @thread js @async */
  getIpAddressAsync(): Promise<Record<string, unknown>>;
  /** @thread js @async */
  getNetworkStateAsync(): Promise<Record<string, unknown>>;
  /** @thread js @sync */
  addListener(eventName: string): void;
  /** @thread js @sync */
  removeListeners(count: number): void;
}
