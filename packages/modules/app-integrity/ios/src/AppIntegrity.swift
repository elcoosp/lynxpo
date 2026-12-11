// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import DeviceCheck
import Foundation

/// Swift shim for the app-integrity module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1: DeviceCheck token
/// delivery is asynchronous (completion handler) while the
/// generated spec returns synchronously, so support is reported
/// honestly instead of pretending a token was minted.
/// Registration name stays `AppIntegrity` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("AppIntegrity") @interface AppIntegrity
@objc(AppIntegrity)
public final class AppIntegrity: NSObject, AppIntegritySpec {

  @objc public static var name: String { "AppIntegrity" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "integrityTokenAsync": "integrityTokenAsync:",
      "codeHashAsync": "codeHashAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailableAsync() -> Bool {
    Self.supported
  }

  @objc public func integrityTokenAsync(_ options: String) -> Any {
    _ = options
    let supported = Self.supported
    return [
      "available": supported,
      "token": false,
      "source": "DeviceCheck",
      "error": supported
        ? "DeviceCheck token delivery is asynchronous (pending native integration)."
        : "DeviceCheck is not supported on this device/iOS version.",
    ] as [String: Any]
  }

  @objc public func codeHashAsync() -> Any {
    [
      "available": false,
      "error": "App signing-certificate SHA-256 requires a packaged IPA (TestFlight/App Store). The debug build is not signed by Apple.",
      "source": "Bundle",
    ] as [String: Any]
  }

  private static var supported: Bool {
    if #available(iOS 14.0, *) {
      return DCDevice.current.isSupported
    }
    return false
  }
}
