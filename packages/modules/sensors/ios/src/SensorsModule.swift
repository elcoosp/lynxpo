// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import CoreMotion
import Foundation

/// Swift shim for the sensors module (integration tranche,
/// replacing the legacy ObjC twin). One-shot accelerometer/gyro
/// samples are pulled synchronously from the shared motion manager
/// exactly as legacy did (start, read, stop). Registration name
/// stays `SensorsModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("SensorsModule") @interface SensorsModule
@objc(SensorsModule)
public final class SensorsModule: NSObject, SensorsModuleSpec {

  @objc public static var name: String { "SensorsModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getAccelerometer": "getAccelerometer",
      "getGyroscope": "getGyroscope",
      "isAvailable": "isAvailable",
      "getAccelerometerAsync": "getAccelerometerAsync",
      "getGyroscopeAsync": "getGyroscopeAsync",
      "isAvailableAsync": "isAvailableAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  private static let motionManager = CMMotionManager()

  @objc public func getAccelerometer() -> Any? {
    Self.reading(kind: "accelerometer")
  }

  @objc public func getGyroscope() -> Any? {
    Self.reading(kind: "gyroscope")
  }

  @objc public func isAvailable() -> Bool {
    Self.motionManager.isAccelerometerAvailable || Self.motionManager.isGyroAvailable
  }

  @objc public func getAccelerometerAsync() -> Any {
    getAccelerometer() ?? NSNull()
  }

  @objc public func getGyroscopeAsync() -> Any {
    getGyroscope() ?? NSNull()
  }

  @objc public func isAvailableAsync() -> Any {
    NSNumber(value: isAvailable())
  }

  private static func reading(kind: String) -> [String: Any] {
    let manager = motionManager
    var x = 0.0
    var y = 0.0
    var z = 0.0
    if kind == "accelerometer" {
      if manager.isAccelerometerAvailable {
        manager.startAccelerometerUpdates()
        if let data = manager.accelerometerData {
          x = data.acceleration.x
          y = data.acceleration.y
          z = data.acceleration.z
        }
        manager.stopAccelerometerUpdates()
      }
    } else if kind == "gyroscope" {
      if manager.isGyroAvailable {
        manager.startGyroUpdates()
        if let data = manager.gyroData {
          x = data.rotationRate.x
          y = data.rotationRate.y
          z = data.rotationRate.z
        }
        manager.stopGyroUpdates()
      }
    }
    return ["x": x, "y": y, "z": z]
  }
}
