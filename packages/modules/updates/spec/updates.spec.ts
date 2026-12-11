/**
 * @module updates
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.updates
 *
 * OS-API shim module (Expo Updates-style OTA surface). Async methods
 * resolve to records/booleans per the legacy types + facade
 * passthroughs. No playground showcase hook exists for this module.
 */
export interface UpdatesModuleSpec {
  /** @thread js @async */
  getNativeStateAsync(): Promise<Record<string, unknown>>;

  /** @thread js @async */
  checkForUpdateAsync(): Promise<Record<string, unknown>>;

  /** @thread js @async */
  fetchUpdateAsync(): Promise<Record<string, unknown>>;

  /** @thread js @async */
  isUpdateAvailableAsync(): Promise<boolean>;

  /** @thread js @async */
  reloadAsync(): Promise<void>;
}
