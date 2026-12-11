// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the appearance module (integration tranche,
/// replacing the legacy ObjC twin). Scheme is read from the system
/// trait collection and setting it is a safe no-op, exactly as the
/// legacy twin behaved. Registration name stays `Appearance`
/// via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("Appearance") @interface Appearance
@objc(Appearance)
public final class Appearance: NSObject, AppearanceSpec {

  @objc public static var name: String { "Appearance" }

  @objc public static var methodLookup: [String: String] {
    [
      "getColorScheme": "getColorScheme",
      "setColorScheme": "setColorScheme:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getColorScheme() -> String {
    if #available(iOS 13.0, *) {
      return UITraitCollection.current.userInterfaceStyle == .dark ? "dark" : "light"
    }
    return "light"
  }

  @objc public func setColorScheme(_ scheme: String) {
    // Appearance is read from the system; setting is a safe no-op
    // kept for API parity.
    _ = scheme
  }
}
