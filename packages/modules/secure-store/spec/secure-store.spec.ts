/**
 * @module secure-store
 * @platforms ios,android
 * @class A
 * @native-package com.lynxpo.securestore
 *
 * Portable Rust core (AES-GCM via RustCrypto). Key custody stays in the OS
 * Keychain/Keystore shims; only the cryptographic envelope is portable.
 */
export interface SecureStoreModuleSpec {
  /** @thread js @sync */
  isAvailable(): boolean;

  /** @thread js @async */
  setItemAsync(key: string, value: string): Promise<void>;

  /** @thread js @async */
  getItemAsync(key: string): Promise<string | null>;

  /** @thread js @async */
  deleteItemAsync(key: string): Promise<void>;

  /** @thread js @async */
  isAvailableAsync(): Promise<boolean>;
}
