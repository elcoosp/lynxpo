// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import Security

/// Swift shim for the secure-store module (integration tranche,
/// replacing the legacy ObjC twin). Keychain generic-password
/// storage ported 1:1. The keychain service string deliberately
/// stays `com.lynxpo.securestore` — renaming it would orphan items
/// already stored under the legacy service. Registration name
/// stays `SecureStoreModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("SecureStoreModule") @interface SecureStoreModule
@objc(SecureStoreModule)
public final class SecureStoreModule: NSObject, SecureStoreModuleSpec {

  @objc public static var name: String { "SecureStoreModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailable": "isAvailable",
      "setItemAsync": "setItemAsync:value:",
      "getItemAsync": "getItemAsync:",
      "deleteItemAsync": "deleteItemAsync:",
      "isAvailableAsync": "isAvailableAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  private static let service = "com.lynxpo.securestore"

  @objc public func isAvailable() -> Bool { true }

  @objc public func isAvailableAsync() -> Any {
    NSNumber(value: isAvailable())
  }

  @objc public func setItemAsync(_ key: String, value: String) -> Any {
    if key.isEmpty { return NSNull() }
    var query = Self.query(for: key)
    SecItemDelete(query as CFDictionary)
    query[kSecValueData as String] = Data(value.utf8)
    query[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlock
    _ = SecItemAdd(query as CFDictionary, nil)
    return NSNull()
  }

  @objc public func getItemAsync(_ key: String) -> Any {
    if key.isEmpty { return NSNull() }
    var query = Self.query(for: key)
    query[kSecReturnData as String] = true
    query[kSecMatchLimit as String] = kSecMatchLimitOne
    var result: CFTypeRef?
    let status = SecItemCopyMatching(query as CFDictionary, &result)
    if status == errSecSuccess, let result,
       let data = result as? Data,
       let value = String(data: data, encoding: .utf8) {
      return value
    }
    // Expo returns null for a missing key rather than rejecting.
    return NSNull()
  }

  @objc public func deleteItemAsync(_ key: String) -> Any {
    if key.isEmpty { return NSNull() }
    SecItemDelete(Self.query(for: key) as CFDictionary)
    return NSNull()
  }

  private static func query(for key: String) -> [String: Any] {
    [
      kSecClass as String: kSecClassGenericPassword,
      kSecAttrAccount as String: Data(key.utf8),
      kSecAttrService as String: service,
    ]
  }
}
