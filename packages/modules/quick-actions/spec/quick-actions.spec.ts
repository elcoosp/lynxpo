/**
 * @module quick-actions
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.quickactions
 *
 * OS-API shim module (UIApplicationShortcutItem / ShortcutManager).
 * Shortcut lists resolve to typed record arrays (both twins return
 * arrays of shortcut maps; codemod Record fallbacks corrected here).
 * No playground showcase hook exists for this module.
 */
export interface QuickActionsModuleSpec {
  /** @thread js @async */
  getShortcutItemsAsync(): Promise<Array<Record<string, unknown>>>;

  /** @thread js @async */
  setShortcutItemsAsync(items: Array<Record<string, unknown>>): Promise<void>;

  /** @thread js @async */
  clearShortcutItemsAsync(): Promise<void>;

  /** @thread js @async */
  initialActionAsync(): Promise<Record<string, unknown>>;
}
