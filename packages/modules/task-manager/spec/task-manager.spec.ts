/**
 * @module task-manager
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.taskmanager
 * @native TaskManager
 *
 * OS-API shim module (background-task registry). All methods are
 * synchronous in the legacy facade despite the `Async` name on
 * `unregisterTaskAsync` (codemod Promise lift corrected here);
 * `getRegisteredTasks` resolves to a string array per facade typing.
 */
export interface TaskManagerSpec {
  /** @thread js @sync */
  isTaskRegistered(taskName: string): boolean;

  /** @thread js @sync */
  getRegisteredTasks(): string[];

  /** @thread js @sync */
  unregisterTaskAsync(taskName: string): void;
}
