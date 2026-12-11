/**
 * @module background-fetch
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.backgroundfetch
 * @native BackgroundFetch
 *
 * OS-API shim module (BGTaskScheduler / JobScheduler). Despite their
 * `Async` names, `registerTaskAsync`/`unregisterTaskAsync` are
 * synchronous void commands in the legacy facade and both twins, so
 * they stay `@sync` (codemod Promise lift corrected). Registration
 * carries the iOS `UIBackgroundModes` declaration annotation from the
 * frozen `docs/permissions/` data (Android background fetch via
 * JobScheduler/WorkManager is implicit — no runtime permission).
 */
export interface BackgroundFetchSpec {
  /** @thread js @sync */
  getStatus(): Record<string, unknown>;

  /** @thread js @sync @permission ios:UIBackgroundModes */
  registerTaskAsync(taskName: string): void;

  /** @thread js @sync @permission ios:UIBackgroundModes */
  unregisterTaskAsync(taskName: string): void;
}
