// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the device module (integration tranche, replacing
/// the legacy ObjC twin). Registration name stays `DeviceModule` via
/// the `@objc` name; methods mirror the generated `DeviceModuleSpec`
/// protocol ported 1:1 from the ObjC implementation.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("DeviceModule") @interface DeviceModule
@objc(DeviceModule)
public final class DeviceModule: NSObject, DeviceModuleSpec {

  @objc public static var name: String { "DeviceModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isDevice": "isDevice",
      "brand": "brand",
      "manufacturer": "manufacturer",
      "modelName": "modelName",
      "designName": "designName",
      "productName": "productName",
      "deviceYearClass": "deviceYearClass",
      "totalMemory": "totalMemory",
      "deviceType": "deviceType",
      "osName": "osName",
      "osVersion": "osVersion",
      "osBuildId": "osBuildId",
      "osInternalBuildId": "osInternalBuildId",
      "osBuildFingerprint": "osBuildFingerprint",
      "platformApiLevel": "platformApiLevel",
      "deviceName": "deviceName",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isDevice() -> Bool {
    let machine = Self.machineModel()
    let isSimulator =
      machine.hasPrefix("x86_64") || machine.hasPrefix("arm64")
      || machine.hasPrefix("Apple")
    return !isSimulator
  }

  @objc public func brand() -> String { "Apple" }

  @objc public func manufacturer() -> String { "Apple" }

  @objc public func modelName() -> String { Self.machineModel() }

  @objc public func designName() -> String { Self.machineModel() }

  @objc public func productName() -> String { Self.machineModel() }

  @objc public func deviceYearClass() -> Double {
    let machine = Self.machineModel()
    if machine.hasPrefix("iPhone") {
      let generation =
        Int(machine.split(separator: ",").last.map(String.init) ?? "") ?? 0
      return Double(2007 + (generation > 0 ? generation : 0) + (generation >= 17 ? 18 : 0))
    }
    return 0
  }

  @objc public func totalMemory() -> Double {
    Double(ProcessInfo.processInfo.physicalMemory)
  }

  @objc public func deviceType() -> Double {
    // 1 = PHONE (mirrors Android DeviceType.PHONE)
    1
  }

  @objc public func osName() -> String { "iOS" }

  @objc public func osVersion() -> String {
    UIDevice.current.systemVersion
  }

  @objc public func osBuildId() -> String {
    Self.osBuildVersion() ?? ""
  }

  @objc public func osInternalBuildId() -> String { "" }

  @objc public func osBuildFingerprint() -> String { "" }

  @objc public func platformApiLevel() -> Double {
    let version = UIDevice.current.systemVersion
    return Double(version.split(separator: ".").first.map(String.init) ?? "") ?? 0
  }

  @objc public func deviceName() -> String {
    UIDevice.current.name
  }

  private static func machineModel() -> String {
    var systemInfo = utsname()
    uname(&systemInfo)
    let mirror = Mirror(reflecting: systemInfo.machine)
    var result = ""
    for child in mirror.children {
      if let value = child.value as? CChar, value != 0 {
        result.append(String(UnicodeScalar(UInt8(bitPattern: value))))
      }
    }
    return result
  }

  private static func osBuildVersion() -> String? {
    let systemVersion =
      NSDictionary(contentsOfFile: "/System/Library/CoreServices/SystemVersion.plist")
    return systemVersion?["ProductBuildVersion"] as? String
  }
}
