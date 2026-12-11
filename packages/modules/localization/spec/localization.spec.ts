/**
 * @module localization
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.localization
 *
 * OS-API shim module (Locale / NSLocale). List returns resolve to
 * typed record arrays per the legacy facade typings (codemod Record
 * fallback corrected here).
 */
export interface LocalizationModuleSpec {
  /** @thread js @sync */
  getLocales(): Array<Record<string, unknown>>;

  /** @thread js @sync */
  getCalendars(): Array<Record<string, unknown>>;
}
