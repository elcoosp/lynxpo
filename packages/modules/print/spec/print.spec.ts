/**
 * @module print
 * @platforms android,ios
 * @class B
 * @native-package com.strata.print
 * @native Print
 *
 * OS-API shim module (UIPrintInteractionController / PrintManager).
 * `printAsync` is a synchronous void command in the legacy facade
 * despite its name (codemod Promise lift corrected here); presenting
 * the print UI runs on the main thread. `selectPrinter` resolves to
 * a record per the legacy facade typing.
 */
export interface PrintSpec {
  /** @thread main @sync */
  printAsync(uri: string): void;

  /** @thread js @sync */
  selectPrinter(): Record<string, unknown>;

  /** @thread js @sync */
  isAvailable(): boolean;
}
