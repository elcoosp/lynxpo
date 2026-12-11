/**
 * @module local-authentication
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.localauthentication
 *
 * OS-API shim module (LocalAuthentication / BiometricPrompt). The
 * prompt-presenting `authenticateAsync` carries the biometrics
 * `@permission` annotation from the frozen `docs/permissions/` data;
 * the legacy callback form resolves to a Promise (the legacy facade
 * already wrapped it that way). Async getter returns follow the legacy
 * facade typings (`Promise<string>` for level/types — the codemod's
 * number/Record fallbacks are corrected here).
 */
export interface LocalAuthenticationModuleSpec {
  /** @thread js @sync */
  hasHardware(): boolean;

  /** @thread js @sync */
  isEnrolled(): boolean;

  /** @thread js @sync */
  getEnrolledLevel(): string | null;

  /** @thread js @sync */
  supportedAuthenticationTypes(): string | null;

  /** @thread js @async */
  hasHardwareAsync(): Promise<boolean>;

  /** @thread js @async */
  isEnrolledAsync(): Promise<boolean>;

  /** @thread js @async */
  getEnrolledLevelAsync(): Promise<string>;

  /** @thread js @async */
  supportedAuthenticationTypesAsync(): Promise<string>;

  /** @thread main @async @permission android:android.permission.USE_BIOMETRIC ios:NSFaceIDUsageDescription */
  authenticateAsync(prompt: string): Promise<Record<string, unknown>>;
}
