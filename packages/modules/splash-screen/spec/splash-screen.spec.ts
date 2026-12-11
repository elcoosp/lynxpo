/**
 * @module splash-screen
 * @platforms android,ios
 * @native-package com.lynxpo.splashscreen
 * @class B
 *
 * Lifted from legacy types/index.d.ts. Review migration/splash-screen/report.json.
 */
export interface SplashScreenModuleSpec {
  /** @thread js @async */
  hideAsync(): Promise<string>;
  /** @thread js @async */
  preventAutoHideAsync(): Promise<string | null>;
  /** @thread js @async */
  statusAsync(): Promise<string>;
}
