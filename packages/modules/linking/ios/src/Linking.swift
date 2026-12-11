// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the linking module (integration tranche,
/// replacing the legacy ObjC twin). URL opening lands with native
/// integration; the legacy stub values (empty initial URL, cannot
/// open, no-op open) are preserved 1:1. Registration name stays
/// `Linking` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("Linking") @interface Linking
@objc(Linking)
public final class Linking: NSObject, LinkingSpec {

  @objc public static var name: String { "Linking" }

  @objc public static var methodLookup: [String: String] {
    [
      "getInitialURL": "getInitialURL",
      "canOpenURL": "canOpenURL:",
      "openURL": "openURL:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getInitialURL() -> String { "" }

  @objc public func canOpenURL(_ url: String) -> Bool {
    _ = url
    return false
  }

  @objc public func openURL(_ url: String) {
    _ = url
  }
}
