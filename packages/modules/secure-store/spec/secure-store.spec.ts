/**
 * @module secure-store
 * @platforms ios,android
 * @class A
 *
 * Portable Rust core (AES-GCM via RustCrypto). Key custody stays in the OS
 * Keychain/Keystore shims; only the cryptographic envelope is portable.
 */
export interface SecureStoreSpec {
  /** @thread js @async */
  setItem(key: string, value: string): Promise<void>;

  /** @thread js @async */
  getItem(key: string): Promise<string | null>;

  /** @thread js @async */
  deleteItem(key: string): Promise<void>;

  /** @thread js @async */
  isAvailable(): Promise<boolean>;
}
