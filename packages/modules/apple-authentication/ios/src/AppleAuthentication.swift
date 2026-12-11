// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import AuthenticationServices
import Foundation

/// Swift shim for the apple-authentication module (integration
/// tranche, replacing the legacy ObjC twin). The authorization
/// flow and credential-state lookup are asynchronous (delegate/
/// completion delivery) while the generated spec resolves
/// synchronously, so — as the adapted ObjC twin did — support is
/// reported honestly instead of starting a flow whose result
/// cannot be delivered. The presentation/delegate wiring lands
/// with the async result channel. Registration name stays
/// `AppleAuthentication` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("AppleAuthentication") @interface AppleAuthentication
@objc(AppleAuthentication)
public final class AppleAuthentication: NSObject, AppleAuthenticationSpec {

  @objc public static var name: String { "AppleAuthentication" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "credentialAsync": "credentialAsync:",
      "credentialStateAsync": "credentialStateAsync:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailableAsync() -> Bool {
    if #available(iOS 13.0, *) { return true }
    return false
  }

  @objc public func credentialAsync(_ options: String) -> Any {
    _ = options
    return [
      "available": false,
      "error": "Sign in with Apple result delivery is asynchronous (pending native integration).",
      "source": "AuthenticationServices",
    ] as [String: Any]
  }

  @objc public func credentialStateAsync(_ user: String) -> Any {
    _ = user
    return "unsupported"
  }
}
