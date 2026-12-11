/**
 * @module linking
 * @platforms android,ios
 * @native-package com.lynxpo.linking
 * @class B
 * @native Linking
 *
 * Lifted from legacy types/index.d.ts. Review migration/linking/report.json.
 */
export interface LinkingSpec {
  /** @thread js @sync */
  getInitialURL(): string;
  /** @thread js @sync */
  canOpenURL(url: string): boolean;
  /** @thread js @sync */
  openURL(url: string): void;
}
