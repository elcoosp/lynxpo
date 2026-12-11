/**
 * @module network-addons
 * @platforms android,ios
 * @class B
 * @native-package com.strata.networkaddons
 * @native NetworkAddons
 *
 * OS-API shim module (TLS/network instrumentation add-ons). Despite
 * their `Async` names, all methods are synchronous in the legacy
 * facade and both native twins, so they stay `@sync` (codemod Promise
 * lifts corrected here from facade evidence).
 */
export interface NetworkAddonsSpec {
  /** @thread js @sync */
  isAvailableAsync(): boolean;

  /** @thread js @sync */
  certificateInfoAsync(host: string): Record<string, unknown>;

  /** @thread js @sync */
  addInterceptorAsync(name: string): boolean;
}
