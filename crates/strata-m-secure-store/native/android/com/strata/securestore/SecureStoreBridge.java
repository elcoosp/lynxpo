package com.strata.securestore;

/**
 * Generated JNI binding for the Rust secure-store core.
 *
 * <p>Byte arrays cross the boundary; the Kotlin/Java shim owns UTF-8 encoding.
 * The native library is loaded by the generated module shim.
 */
public final class SecureStoreBridge {
  private SecureStoreBridge() {}

  /** Seal plaintext under a 32-byte key with AAD. Returns nonce||ciphertext or null. */
  public static native byte[] seal(byte[] key, byte[] plaintext, byte[] aad);

  /** Open an envelope. Returns plaintext, or null on any authentication failure. */
  public static native byte[] open(byte[] key, byte[] envelope, byte[] aad);

  /** Rust-side smoke test. */
  public static native boolean selfTest();
}
