/**
 * @module status-bar
 * @platforms android,ios
 * @native-package com.strata.statusbar
 * @class B
 * @native StatusBar
 *
 * Lifted from legacy types/index.d.ts. Review migration/status-bar/report.json.
 */
export interface StatusBarSpec {
  /** @thread js @sync */
  setStyle(style: string): void;
  /** @thread js @sync */
  setHidden(hidden: boolean): void;
  /** @thread js @sync */
  setNetworkActivityIndicatorVisible(visible: boolean): void;
  /** @thread main @sync */
  setBackgroundColor(color: string): void;
}
