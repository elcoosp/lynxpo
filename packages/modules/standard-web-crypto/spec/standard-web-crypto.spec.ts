/**
 * @module standard-web-crypto
 * @platforms android,ios
 * @class A
 * @native-package com.strata.standardwebcrypto
 * @native StandardWebCrypto
 *
 * Portable WebCrypto-subset core. The Rust core (over the shared
 * `strata-m-crypto` digests/randomness) owns algorithm-name resolution
 * (contains-match, SHA-256 default), hex encoding, and the legacy
 * string-length parsing for random bytes.
 */
export interface StandardWebCryptoSpec {
  /** @thread js @async */
  isAvailableAsync(): Promise<boolean>;

  /** @thread js @async */
  randomBytesAsync(length: string): Promise<string>;

  /** @thread js @async */
  digestAsync(algorithm: string, data: string): Promise<string>;
}
