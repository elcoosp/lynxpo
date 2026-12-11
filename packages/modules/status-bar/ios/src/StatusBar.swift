// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the status-bar module (integration tranche,
/// replacing the legacy ObjC twin). The legacy iOS twin was a stub
/// (all setters ignored); preserved 1:1 until UIApplication status
/// bar styling lands with native integration. Registration name
/// stays `StatusBar` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("StatusBar") @interface StatusBar
@objc(StatusBar)
public final class StatusBar: NSObject, StatusBarSpec {

  @objc public static var name: String { "StatusBar" }

  @objc public static var methodLookup: [String: String] {
    [
      "setStyle": "setStyle:",
      "setHidden": "setHidden:",
      "setNetworkActivityIndicatorVisible": "setNetworkActivityIndicatorVisible:",
      "setBackgroundColor": "setBackgroundColor:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func setStyle(_ style: String) {
    _ = style
  }

  @objc public func setHidden(_ hidden: Bool) {
    _ = hidden
  }

  @objc public func setNetworkActivityIndicatorVisible(_ visible: Bool) {
    _ = visible
  }

  @objc public func setBackgroundColor(_ color: String) {
    _ = color
  }
}
