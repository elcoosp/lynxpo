/**
 * @module appearance
 * @platforms android,ios
 * @native Appearance
 * @native-package com.lynxpo.appearance
 * @class B
 *
 * Lifted from legacy types/index.d.ts. Review migration/appearance/report.json.
 */
export interface AppearanceSpec {
  /** @thread main @sync */
  getColorScheme(): string;
  /** @thread main @sync */
  setColorScheme(scheme: string): void;
}
