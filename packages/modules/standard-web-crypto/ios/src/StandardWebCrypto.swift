// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import CryptoKit
import Foundation
import Security

/// Swift shim for the standard-web-crypto module (integration
/// tranche, replacing the legacy ObjC twin). Digest algorithm
/// selection mirrors the legacy tolerance (SHA-1/SHA-384/SHA-512/
/// MD5 substrings, SHA-256 fallback) via CryptoKit; random bytes
/// come from SecRandomCopyBytes and are hex-encoded as legacy.
/// Registration name stays `StandardWebCrypto` via `@objc`.
@objc(StandardWebCrypto)
public final class StandardWebCrypto: NSObject, StandardWebCryptoSpec {
  @objc public func isAvailableAsync() -> Any {
    NSNumber(value: true)
  }

  @objc public func randomBytesAsync(_ length: String) -> Any {
    let count = Int(length) ?? 0
    if count <= 0 { return "" }
    var bytes = [UInt8](repeating: 0, count: count)
    let status = SecRandomCopyBytes(kSecRandomDefault, count, &bytes)
    if status != errSecSuccess { return NSNull() }
    return Self.hex(bytes)
  }

  @objc public func digestAsync(_ algorithm: String, data: String) -> Any {
    let input = [UInt8](data.utf8)
    let upper = algorithm.uppercased()
    let digest: [UInt8]
    if upper.contains("SHA-1") || upper == "SHA1" {
      digest = Self.bytes(of: Insecure.SHA1.hash(data: input))
    } else if upper.contains("SHA-384") {
      digest = Self.bytes(of: SHA384.hash(data: input))
    } else if upper.contains("SHA-512") {
      digest = Self.bytes(of: SHA512.hash(data: input))
    } else if upper.contains("MD5") {
      digest = Self.bytes(of: Insecure.MD5.hash(data: input))
    } else {
      digest = Self.bytes(of: SHA256.hash(data: input))
    }
    return Self.hex(digest)
  }

  private static func bytes<D: Digest>(of digest: D) -> [UInt8] {
    Array(digest)
  }

  private static func hex(_ bytes: [UInt8]) -> String {
    bytes.map { String(format: "%02x", $0) }.joined()
  }
}
