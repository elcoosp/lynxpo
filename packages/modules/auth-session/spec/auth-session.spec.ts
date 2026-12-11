/**
 * @module auth-session
 * @platforms android,ios
 * @class B
 * @native-package com.strata.authsession
 * @native AuthSession
 *
 * OS-API shim module (Expo AuthSession-style redirect surface).
 * Despite their `Async` names all three methods are synchronous in
 * the legacy facade and both native twins, so the spec keeps them
 * `@sync` (the codemod's name-based Promise lift is corrected here
 * from facade evidence).
 */
export interface AuthSessionSpec {
  /** @thread js @sync */
  isAvailableAsync(): boolean;

  /** @thread js @sync */
  redirectUriAsync(): string;

  /** @thread js @sync */
  providerInfoAsync(): Record<string, unknown>;
}
