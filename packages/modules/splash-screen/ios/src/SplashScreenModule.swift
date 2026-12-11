// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the splash-screen module (integration tranche,
/// replacing the legacy ObjC twin). The host has no native splash
/// screen to control — it is already hidden once the Lynx view
/// mounts — so the legacy immediate resolutions are preserved 1:1.
/// Registration name stays `SplashScreenModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("SplashScreenModule") @interface SplashScreenModule
@objc(SplashScreenModule)
public final class SplashScreenModule: NSObject, SplashScreenModuleSpec {

  @objc public static var name: String { "SplashScreenModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "hideAsync": "hideAsync",
      "preventAutoHideAsync": "preventAutoHideAsync",
      "statusAsync": "statusAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func hideAsync() -> Any { "hidden" }

  @objc public func preventAutoHideAsync() -> Any {
    // Legacy twin returned nil here (the splash is already hidden).
    NSNull()
  }

  @objc public func statusAsync() -> Any { "hidden" }
}
