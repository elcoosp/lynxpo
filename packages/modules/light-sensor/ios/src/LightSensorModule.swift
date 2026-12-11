// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the light-sensor module (integration tranche,
/// M8 module authored without a legacy twin). iOS exposes no
/// ambient-light sensor API to apps, so availability is honestly
/// false and permissions report undetermined (there is nothing to
/// request). Registration name stays `LightSensorModule` via
/// `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("LightSensorModule") @interface LightSensorModule
@objc(LightSensorModule)
public final class LightSensorModule: NSObject, LightSensorModuleSpec {

  @objc public static var name: String { "LightSensorModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "getPermissionsAsync": "getPermissionsAsync",
      "requestPermissionsAsync": "requestPermissionsAsync",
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
  @objc public func isAvailableAsync() -> Any {
    NSNumber(value: false)
  }

  @objc public func getPermissionsAsync() -> Any {
    Self.undetermined
  }

  @objc public func requestPermissionsAsync() -> Any {
    Self.undetermined
  }

  @objc public func addListener(_ eventName: String) {
    _ = eventName
  }

  @objc public func removeListeners(_ count: Double) {
    _ = count
  }

  private static var undetermined: [String: Any] {
    ["status": "undetermined", "granted": false, "canAskAgain": false]
  }
}
