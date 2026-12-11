// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import CryptoKit
import Foundation
import Security

/// Swift shim for the crypto module (integration tranche,
/// replacing the legacy ObjC twin). Exact-name digest selection
/// (SHA1/SHA256/SHA384/SHA512/MD5, otherwise nil as legacy),
/// HEX/BASE64 output, SecRandomCopyBytes base64 (1..1024 bytes),
/// and UUID generation. Registration name stays `CryptoModule`
/// via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("CryptoModule") @interface CryptoModule
@objc(CryptoModule)
public final class CryptoModule: NSObject, CryptoModuleSpec {

  @objc public static var name: String { "CryptoModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getRandomBytes": "getRandomBytes:",
      "randomUUID": "randomUUID",
      "getRandomBytesAsync": "getRandomBytesAsync:",
      "digestString": "digestString:data:encoding:",
      "digestStringAsync": "digestStringAsync:data:encoding:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getRandomBytes(_ byteCount: Double) -> String? {
    let count = Int(byteCount)
    if count <= 0 || count > 1024 { return nil }
    var bytes = [UInt8](repeating: 0, count: count)
    if SecRandomCopyBytes(kSecRandomDefault, count, &bytes) != errSecSuccess {
      return nil
    }
    return Data(bytes).base64EncodedString()
  }

  @objc public func randomUUID() -> String {
    UUID().uuidString
  }

  @objc public func digestString(_ algorithm: String, data: String, encoding: String) -> String? {
    guard let digest = Self.digestData(for: algorithm, input: [UInt8](data.utf8)) else {
      return nil
    }
    if encoding == "BASE64" {
      return Data(digest).base64EncodedString()
    }
    return digest.map { String(format: "%02x", $0) }.joined()
  }

  @objc public func getRandomBytesAsync(_ byteCount: Double) -> Any {
    if let result = getRandomBytes(byteCount) { return result }
    return NSNull()
  }

  @objc public func digestStringAsync(_ algorithm: String, data: String, encoding: String) -> Any {
    if let result = digestString(algorithm, data: data, encoding: encoding) {
      return result
    }
    return NSNull()
  }

  private static func digestData(for algorithm: String, input: [UInt8]) -> [UInt8]? {
    guard #available(iOS 13.0, *) else { return nil }
    switch algorithm {
    case "SHA1":
      return Array(Insecure.SHA1.hash(data: input))
    case "SHA256":
      return Array(SHA256.hash(data: input))
    case "SHA384":
      return Array(SHA384.hash(data: input))
    case "SHA512":
      return Array(SHA512.hash(data: input))
    case "MD5":
      return Array(Insecure.MD5.hash(data: input))
    default:
      return nil
    }
  }
}
