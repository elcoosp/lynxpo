/**
 * @module receive-sharing
 * @platforms android,ios
 * @class B
 * @native-package com.strata.receivesharing
 *
 * OS-API shim module (shared-intent delivery). Shapes follow the
 * legacy facade: `getInitialIntentAsync`/`addListener` are
 * Promise-typed passthroughs, while `hasIntentAsync` is a synchronous
 * boolean in both twins (codemod name-based lifts corrected here).
 * No playground showcase hook exists for this module.
 */
export interface ReceiveSharingModuleSpec {
  /** @thread js @async */
  getInitialIntentAsync(): Promise<Record<string, unknown>>;

  /** @thread js @sync */
  hasIntentAsync(): boolean;

  /** @thread js @async */
  addListener(event: string): Promise<void>;
}
