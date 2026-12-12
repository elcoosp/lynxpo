// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import android.content.Context;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.security.SecureRandom;
import java.util.Locale;
import java.util.UUID;

/**
 * Android counterpart of the iOS {@code CryptoModule}. Exposes cryptographic
 * primitives to JS via {@code NativeModules.CryptoModule}, faithfully porting
 * the native method surface of Expo's {@code expo-crypto} (latest) module.
 * Method names MUST match the iOS {@code methodLookup} keys so the shared
 * {@code @lynxpo/mods-crypto} accessors resolve on both platforms.
 */
public class CryptoModule {
  private final android.content.Context mContext;

  public CryptoModule(android.content.Context context) {
    this.mContext = context;
  }

  public String digestString(String algorithm, String data, String encoding) {
    try {
      MessageDigest md = MessageDigest.getInstance(toJcaAlgorithm(algorithm));
      byte[] digest = md.digest(data.getBytes("UTF-8"));
      if ("BASE64".equalsIgnoreCase(encoding)) {
        return android.util.Base64.encodeToString(digest, android.util.Base64.NO_WRAP);
      }
      return toHex(digest); // default HEX
    } catch (Exception e) {
      return null;
    }
  }

  public String getRandomBytes(double byteCount) {
    int count = (int) byteCount;
    if (count <= 0 || count > 1024) {
      return null;
    }
    byte[] bytes = new byte[count];
    new SecureRandom().nextBytes(bytes);
    return android.util.Base64.encodeToString(bytes, android.util.Base64.NO_WRAP);
  }

  public String randomUUID() {
    return UUID.randomUUID().toString();
  }

  public String digestStringAsync(final String algorithm, final String data, final String encoding) {
    try {
      String result = digestString(algorithm, data, encoding);
      if (result != null) {
        return result;
      } else {
        return null;
      }
    } catch (Exception e) {
      return null;
    }
  }

  public String getRandomBytesAsync(final double byteCount) {
    return getRandomBytes(byteCount);
  }

  private static String toJcaAlgorithm(String algorithm) throws NoSuchAlgorithmException {
    if (algorithm == null) {
      throw new NoSuchAlgorithmException("null");
    }
    switch (algorithm.toUpperCase(Locale.ROOT)) {
      case "SHA1":
        return "SHA-1";
      case "SHA256":
        return "SHA-256";
      case "SHA384":
        return "SHA-384";
      case "SHA512":
        return "SHA-512";
      case "MD5":
        return "MD5";
      default:
        throw new NoSuchAlgorithmException(algorithm);
    }
  }

  private static String toHex(byte[] bytes) {
    StringBuilder sb = new StringBuilder(bytes.length * 2);
    for (byte b : bytes) {
      sb.append(String.format(Locale.ROOT, "%02x", b));
    }
    return sb.toString();
  }
}
