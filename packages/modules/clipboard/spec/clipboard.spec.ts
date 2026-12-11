/**
 * @module clipboard
 * @platforms android,ios
 * @native-package com.strata.clipboard
 * @class B
 *
 * Lifted from legacy types/index.d.ts. Review migration/clipboard/report.json.
 */
export interface ClipboardModuleSpec {
  /** @thread js @sync */
  getString(): string | null;
  /** @thread js @sync */
  hasString(): boolean;
  /** @thread js @async */
  getStringAsync(): Promise<string>;
  /** @thread js @async */
  setStringAsync(text: string): Promise<void>;
  /** @thread js @async */
  hasStringAsync(): Promise<boolean>;
}
