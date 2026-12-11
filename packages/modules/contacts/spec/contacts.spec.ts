/**
 * @module contacts
 * @platforms android,ios
 * @class A
 * @native-package com.lynxpo.contacts
 *
 * Portable contacts core. The Rust core owns permission-status
 * normalization (`granted`/`denied`/`undetermined`) and record counting;
 * native shims only read the OS contacts store and present the system
 * permission dialog. Counts are `0` unless permission is granted.
 */
export interface ContactsModuleSpec {
  /** @thread js @async */
  permissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @sync */
  requestPermission(): void;

  /** @thread js @sync */
  contactCount(): number;

  /** @thread js @sync */
  containerCount(): number;
}
