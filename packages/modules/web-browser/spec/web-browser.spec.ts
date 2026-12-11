/**
 * @module web-browser
 * @platforms android,ios
 * @native-package com.strata.webbrowser
 * @class B
 *
 * Lifted from legacy types/index.d.ts. Review migration/web-browser/report.json.
 */
export interface WebBrowserModuleSpec {
  /** @thread js @sync */
  isAvailable(): boolean;
  /** @thread js @sync */
  initialURL(): string;
}
