// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the keep-awake module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1: activation toggles
/// `UIApplication.isIdleTimerDisabled`. Registration name stays
/// `KeepAwakeModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("KeepAwakeModule") @interface KeepAwakeModule
@objc(KeepAwakeModule)
public final class KeepAwakeModule: NSObject, KeepAwakeModuleSpec {

  @objc public static var name: String { "KeepAwakeModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isActivated": "isActivated",
      "activateAsync": "activateAsync",
      "deactivateAsync": "deactivateAsync",
      "isActivatedAsync": "isActivatedAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isActivated() -> Bool {
    UIApplication.shared.isIdleTimerDisabled
  }

  @objc public func activateAsync() -> Any {
    UIApplication.shared.isIdleTimerDisabled = true
    return NSNull()
  }

  @objc public func deactivateAsync() -> Any {
    UIApplication.shared.isIdleTimerDisabled = false
    return NSNull()
  }

  @objc public func isActivatedAsync() -> Any {
    NSNumber(value: isActivated())
  }
}
