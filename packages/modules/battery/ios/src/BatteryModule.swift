// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import UIKit

/// Swift shim for the battery module (integration tranche pilot,
/// replacing the legacy ObjC twin). Registration name stays
/// `BatteryModule` via the `@objc` name; methods mirror the generated
/// `BatteryModuleSpec` protocol from `spec/battery.spec.ts`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("BatteryModule") @interface BatteryModule
@objc(BatteryModule)
public final class BatteryModule: NSObject, BatteryModuleSpec {

  @objc public static var name: String { "BatteryModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getBatteryLevel": "getBatteryLevel",
      "getBatteryState": "getBatteryState",
      "isLowPowerModeEnabled": "isLowPowerModeEnabled",
      "isBatteryOptimizationEnabled": "isBatteryOptimizationEnabled",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getBatteryLevel() -> Double {
    let device = UIDevice.current
    device.isBatteryMonitoringEnabled = true
    // UIDevice batteryLevel is 0..1, or -1 when unknown.
    return Double(device.batteryLevel)
  }

  @objc public func getBatteryState() -> Double {
    let device = UIDevice.current
    device.isBatteryMonitoringEnabled = true
    // UIDeviceBatteryState raw values map 1:1 onto Expo's BatteryState
    // enum (UNKNOWN=0, UNPLUGGED=1, CHARGING=2, FULL=3, NOT_CHARGING=4).
    return Double(device.batteryState.rawValue)
  }

  @objc public func isLowPowerModeEnabled() -> Bool {
    ProcessInfo.processInfo.isLowPowerModeEnabled
  }

  @objc public func isBatteryOptimizationEnabled() -> Bool {
    // No iOS equivalent for Android battery-optimization exemption.
    false
  }
}
