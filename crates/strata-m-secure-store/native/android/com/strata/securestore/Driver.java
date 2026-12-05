package com.strata.securestore;

import java.nio.charset.StandardCharsets;
import java.util.Arrays;

/** On-device JNI driver (test only). */
public final class Driver {
  static {
    System.load("/data/local/tmp/libstrata_m_secure_store.so");
  }

  public static void main(String[] args) throws Exception {
    int failures = 0;

    if (!SecureStoreBridge.selfTest()) {
      System.out.println("FAIL selfTest");
      failures++;
    } else {
      System.out.println("PASS selfTest");
    }

    byte[] key = new byte[32];
    Arrays.fill(key, (byte) 7);
    byte[] plaintext = "hello strata".getBytes(StandardCharsets.UTF_8);
    byte[] aad = "item-1".getBytes(StandardCharsets.UTF_8);

    byte[] envelope = SecureStoreBridge.seal(key, plaintext, aad);
    if (envelope == null) {
      System.out.println("FAIL seal");
      failures++;
    } else {
      byte[] opened = SecureStoreBridge.open(key, envelope, aad);
      if (!Arrays.equals(opened, plaintext)) {
        System.out.println("FAIL roundtrip");
        failures++;
      } else {
        System.out.println("PASS seal/open roundtrip (" + envelope.length + " bytes)");
      }
    }

    byte[] wrongKey = new byte[32];
    Arrays.fill(wrongKey, (byte) 8);
    if (envelope != null && SecureStoreBridge.open(wrongKey, envelope, aad) != null) {
      System.out.println("FAIL wrong key accepted");
      failures++;
    } else {
      System.out.println("PASS wrong key rejected");
    }

    System.out.println(failures == 0 ? "ALL PASS (jni)" : "FAILURES: " + failures);
    if (failures != 0) {
      throw new AssertionError("jni failures: " + failures);
    }
  }
}
