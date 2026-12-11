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
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("StandardWebCrypto") @interface StandardWebCrypto
@objc(StandardWebCrypto)
public final class StandardWebCrypto: NSObject, StandardWebCryptoSpec {

  @objc public static var name: String { "StandardWebCrypto" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "randomBytesAsync": "randomBytesAsync:",
      "digestAsync": "digestAsync:data:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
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
    guard #available(iOS 13.0, *) else { return NSNull() }
    let digest: [UInt8]
    if upper.contains("SHA-1") || upper == "SHA1" {
      digest = Array(Insecure.SHA1.hash(data: input))
    } else if upper.contains("SHA-384") {
      digest = Array(SHA384.hash(data: input))
    } else if upper.contains("SHA-512") {
      digest = Array(SHA512.hash(data: input))
    } else if upper.contains("MD5") {
      digest = Array(Insecure.MD5.hash(data: input))
    } else {
      digest = Array(SHA256.hash(data: input))
    }
    return Self.hex(digest)
  }


  private static func hex(_ bytes: [UInt8]) -> String {
    bytes.map { String(format: "%02x", $0) }.joined()
  }
}
