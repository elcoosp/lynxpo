/**
 * @module intent-launcher
 * @platforms android,ios
 * @native-package com.strata.intentlauncher
 * @class B
 * @native IntentLauncher
 *
 * Lifted from legacy types/index.d.ts. Review migration/intent-launcher/report.json.
 */
export interface IntentLauncherSpec {
  /** @thread js @sync */
  startActivity(activity: string, data: string): string;
  /** @thread js @async */
  startActivityAsync(options: string): Promise<string>;
  /** @thread js @sync */
  canOpenURL(url: string): boolean;
}
