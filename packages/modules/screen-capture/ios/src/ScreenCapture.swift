// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the screen-capture module (integration tranche,
/// replacing the legacy ObjC twin). The legacy stub answers
/// (available, granted) are preserved 1:1 until screenshotting
/// protections land with native integration. Registration name
/// stays `ScreenCapture` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("ScreenCapture") @interface ScreenCapture
@objc(ScreenCapture)
public final class ScreenCapture: NSObject, ScreenCaptureSpec {

  @objc public static var name: String { "ScreenCapture" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "preventScreenCapture": "preventScreenCapture",
      "allowScreenCapture": "allowScreenCapture",
      "permissionsAsync": "permissionsAsync",
      "requestPermissionsAsync": "requestPermissionsAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailableAsync() -> Bool { true }

  @objc public func preventScreenCapture() -> Bool { true }

  @objc public func allowScreenCapture() -> Bool { true }

  @objc public func permissionsAsync() -> Any { Self.granted }

  @objc public func requestPermissionsAsync() -> Any { Self.granted }

  private static var granted: [String: Any] {
    [
      "granted": true,
      "status": "granted",
      "canAskAgain": true,
      "expires": "never",
    ]
  }
}
