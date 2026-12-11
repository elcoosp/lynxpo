/**
 * @module constants
 * @platforms android,ios
 * @class B
 * @native-package com.strata.constants
 *
 * OS-API shim module (Expo Constants-style environment surface).
 * `systemFonts` resolves to a string array per the legacy facade
 * typing (codemod Record fallback corrected here).
 */
export interface ConstantsModuleSpec {
  /** @thread js @sync */
  appOwnership(): string;

  /** @thread js @sync */
  platform(): string;

  /** @thread js @sync */
  executionEnvironment(): string;

  /** @thread js @sync */
  sessionId(): string;

  /** @thread js @sync */
  installationId(): string;

  /** @thread js @sync */
  isHeadless(): boolean;

  /** @thread js @sync */
  systemFonts(): string[];

  /** @thread js @sync */
  version(): Record<string, unknown>;
}
