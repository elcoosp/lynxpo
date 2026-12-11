/**
 * @module crypto
 * @platforms android,ios
 * @class A
 * @native-package com.strata.crypto
 *
 * Portable crypto core. The Rust core (RustCrypto digests, OS randomness)
 * owns digest and random-bytes semantics; native shims only forward calls.
 * `null` results mirror the legacy contract: unsupported algorithm,
 * out-of-range byte count, or randomness failure.
 */
export interface CryptoModuleSpec {
  /** @thread js @sync */
  getRandomBytes(byteCount: number): string | null;

  /** @thread js @sync */
  randomUUID(): string | null;

  /** @thread js @async */
  getRandomBytesAsync(byteCount: number): Promise<string | null>;

  /** @thread js @sync */
  digestString(
    algorithm: string,
    data: string,
    encoding: string,
  ): string | null;

  /** @thread js @async */
  digestStringAsync(
    algorithm: string,
    data: string,
    encoding: string,
  ): Promise<string | null>;
}
