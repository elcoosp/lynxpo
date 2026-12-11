// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the intent-launcher module (integration tranche,
/// replacing the legacy ObjC twin). The legacy iOS twin was a stub
/// (empty results, nothing opened); preserved 1:1 until native
/// integration wires URL opening. Registration name stays
/// `IntentLauncher` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("IntentLauncher") @interface IntentLauncher
@objc(IntentLauncher)
public final class IntentLauncher: NSObject, IntentLauncherSpec {

  @objc public static var name: String { "IntentLauncher" }

  @objc public static var methodLookup: [String: String] {
    [
      "startActivity": "startActivity:data:",
      "startActivityAsync": "startActivityAsync:",
      "canOpenURL": "canOpenURL:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func startActivity(_ activity: String, data: String) -> String {
    _ = activity
    _ = data
    return ""
  }

  @objc public func startActivityAsync(_ options: String) -> Any {
    _ = options
    return ""
  }

  @objc public func canOpenURL(_ url: String) -> Bool {
    _ = url
    return false
  }
}
