/**
 * @module font
 * @platforms android,ios
 * @class B
 * @native-package com.strata.font
 *
 * OS-API shim module (CTFontManager / Typeface). `loadedFonts`
 * resolves to a string array per the legacy facade typing (codemod
 * Record fallback corrected here); `loadAsync` is a synchronous void
 * command in the legacy facade despite its name, so it stays `@sync`.
 */
export interface FontModuleSpec {
  /** @thread js @sync */
  isLoaded(fontFamily: string): boolean;

  /** @thread js @sync */
  loadedFonts(): string[];

  /** @thread js @sync */
  processFontFamily(fontFamily: string): string;

  /** @thread js @sync */
  loadAsync(fontFamily: string): void;
}
