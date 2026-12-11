/**
 * @module navigation-bar
 * @platforms android,ios
 * @class B
 * @native-package com.strata.navigationbar
 * @native NavigationBar
 *
 * OS-API shim module (Android NavigationBar / iOS bar appearance).
 * `getVisibility` resolves to a record per the legacy facade typing.
 * Thread annotations follow the codemod lift (background-color on the
 * main thread).
 */
export interface NavigationBarSpec {
  /** @thread main @sync */
  setBackgroundColor(color: string): void;

  /** @thread js @sync */
  setButtonStyle(style: string): void;

  /** @thread js @sync */
  setVisibility(visible: boolean): void;

  /** @thread js @sync */
  getVisibility(): Record<string, unknown>;
}
