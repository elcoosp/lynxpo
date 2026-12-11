// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the system-ui module (integration tranche,
/// replacing the legacy ObjC twin). The legacy twin was a stub
/// (black reported, setters ignored); preserved 1:1 until window
/// styling lands with native integration. Registration name stays
/// `SystemUi` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("SystemUi") @interface SystemUi
@objc(SystemUi)
public final class SystemUi: NSObject, SystemUiSpec {

  @objc public static var name: String { "SystemUi" }

  @objc public static var methodLookup: [String: String] {
    [
      "getBackgroundColor": "getBackgroundColor",
      "setBackgroundColor": "setBackgroundColor:",
      "setStatusBarBackgroundColor": "setStatusBarBackgroundColor:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getBackgroundColor() -> String { "#000000" }

  @objc public func setBackgroundColor(_ color: String) {
    _ = color
  }

  @objc public func setStatusBarBackgroundColor(_ color: String) {
    _ = color
  }
}
