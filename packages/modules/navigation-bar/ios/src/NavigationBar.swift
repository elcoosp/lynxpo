// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the navigation-bar module (integration tranche,
/// replacing the legacy ObjC twin). The legacy iOS twin was a stub
/// (setters ignored, visibility always reported visible); preserved
/// 1:1 until window bar styling lands with native integration.
/// Registration name stays `NavigationBar` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("NavigationBar") @interface NavigationBar
@objc(NavigationBar)
public final class NavigationBar: NSObject, NavigationBarSpec {

  @objc public static var name: String { "NavigationBar" }

  @objc public static var methodLookup: [String: String] {
    [
      "setBackgroundColor": "setBackgroundColor:",
      "setButtonStyle": "setButtonStyle:",
      "setVisibility": "setVisibility:",
      "getVisibility": "getVisibility",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func setBackgroundColor(_ color: String) {
    _ = color
  }

  @objc public func setButtonStyle(_ style: String) {
    _ = style
  }

  @objc public func setVisibility(_ visible: Bool) {
    _ = visible
  }

  @objc public func getVisibility() -> Any {
    ["visible": true] as [String: Any]
  }
}
