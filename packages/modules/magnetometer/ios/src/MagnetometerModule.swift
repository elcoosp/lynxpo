// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import CoreMotion
import Foundation

/// Swift shim for the magnetometer module (integration tranche,
/// M8 module authored without a legacy twin). Availability is the
/// real `CMMotionManager.isMagnetometerAvailable` check;
/// magnetometer readings need no permission on iOS, so permissions
/// report granted. Measurement events land with the native event
/// bridge, so listener registration is a no-op for now.
/// Registration name stays `MagnetometerModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("MagnetometerModule") @interface MagnetometerModule
@objc(MagnetometerModule)
public final class MagnetometerModule: NSObject, MagnetometerModuleSpec {

  @objc public static var name: String { "MagnetometerModule" }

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
    NSNumber(value: CMMotionManager().isMagnetometerAvailable)
  }

  @objc public func getPermissionsAsync() -> Any {
    Self.granted
  }

  @objc public func requestPermissionsAsync() -> Any {
    Self.granted
  }

  @objc public func addListener(_ eventName: String) {
    _ = eventName
  }

  @objc public func removeListeners(_ count: Double) {
    _ = count
  }

  private static var granted: [String: Any] {
    ["status": "granted", "granted": true, "canAskAgain": false]
  }
}
