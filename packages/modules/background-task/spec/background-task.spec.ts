/**
 * @module background-task
 * @platforms android,ios
 * @class B
 * @native-package com.strata.backgroundtask
 * @native BackgroundTask
 *
 * OS-API shim module (BGTaskScheduler / WorkManager). Despite their
 * `Async` names, all methods are synchronous in the legacy facade
 * and both native twins, so they stay `@sync` (codemod Promise lift
 * corrected here from facade evidence).
 */
export interface BackgroundTaskSpec {
  /** @thread js @sync */
  isAvailableAsync(): boolean;

  /** @thread js @sync */
  registerTaskAsync(taskName: string, options: string): boolean;

  /** @thread js @sync */
  unregisterTaskAsync(taskName: string): boolean;

  /** @thread js @sync */
  getStatus(): Record<string, unknown>;
}
