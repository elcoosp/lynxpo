// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the auth-session module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1: the redirect URI is
/// the reversed bundle-id scheme, and provider info reports the
/// system browsers (iOS does not expose installed apps by bundle
/// id). Registration name stays `AuthSession` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("AuthSession") @interface AuthSession
@objc(AuthSession)
public final class AuthSession: NSObject, AuthSessionSpec {

  @objc public static var name: String { "AuthSession" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "redirectUriAsync": "redirectUriAsync",
      "providerInfoAsync": "providerInfoAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailableAsync() -> Bool { true }

  @objc public func redirectUriAsync() -> String {
    Self.redirectUri
  }

  @objc public func providerInfoAsync() -> Any {
    [
      "available": true,
      "scheme": Self.redirectUri,
      "google": false,
      "facebook": false,
      "source": "ios-discovery",
    ] as [String: Any]
  }

  private static var redirectUri: String {
    let bid = Bundle.main.bundleIdentifier ?? "com.lynx.explorer"
    let scheme = "com." + bid.split(separator: ".").reversed().joined(separator: ".")
    return scheme + "://expo-auth-session"
  }
}
