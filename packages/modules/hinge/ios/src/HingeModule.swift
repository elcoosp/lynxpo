// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the hinge module (integration tranche, M8
/// module authored without a legacy twin). iOS has no foldable
/// hinge-posture sensor API for apps, so availability is honestly
/// false and there is never a current hinge record. Registration
/// name stays `HingeModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("HingeModule") @interface HingeModule
@objc(HingeModule)
public final class HingeModule: NSObject, HingeModuleSpec {

  @objc public static var name: String { "HingeModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailable": "isAvailable",
      "getHinge": "getHinge",
      "addListener": "addListener:",
      "removeListeners": "removeListeners:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailable() -> Bool { false }

  @objc public func getHinge() -> Any? { nil }

  @objc public func addListener(_ eventName: String) {
    _ = eventName
  }

  @objc public func removeListeners(_ count: Double) {
    _ = count
  }
}
