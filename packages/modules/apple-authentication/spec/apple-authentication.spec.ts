/**
 * @module apple-authentication
 * @platforms android,ios
 * @class B
 * @native-package com.strata.appleauthentication
 * @native AppleAuthentication
 *
 * OS-API shim module (Sign in with Apple / ASAuthorization). Despite
 * its `Async` name, `isAvailableAsync` is a synchronous boolean in
 * the legacy facade (codemod Promise lift corrected here); the two
 * callback forms resolve to Promises per the legacy facade typings.
 */
export interface AppleAuthenticationSpec {
  /** @thread js @sync */
  isAvailableAsync(): boolean;

  /** @thread js @async */
  credentialAsync(options: string): Promise<Record<string, unknown>>;

  /** @thread js @async */
  credentialStateAsync(user: string): Promise<string>;
}
