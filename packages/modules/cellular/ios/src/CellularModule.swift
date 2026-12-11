// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the cellular module (integration tranche,
/// replacing the legacy ObjC twin). CoreTelephony carrier APIs are
/// deprecated and not linked into this host build; on the simulator
/// carrier info is unavailable regardless, so values stay the honest
/// "unknown" defaults the ObjC twin returned (generation 0, nil
/// strings). Registration name stays `CellularModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("CellularModule") @interface CellularModule
@objc(CellularModule)
public final class CellularModule: NSObject, CellularModuleSpec {

  @objc public static var name: String { "CellularModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getCellularGeneration": "getCellularGeneration",
      "getIsoCountryCode": "getIsoCountryCode",
      "getCarrierName": "getCarrierName",
      "getMobileCountryCode": "getMobileCountryCode",
      "getMobileNetworkCode": "getMobileNetworkCode",
      "getCellularGenerationAsync": "getCellularGenerationAsync",
      "getIsoCountryCodeAsync": "getIsoCountryCodeAsync",
      "getCarrierNameAsync": "getCarrierNameAsync",
      "getMobileCountryCodeAsync": "getMobileCountryCodeAsync",
      "getMobileNetworkCodeAsync": "getMobileNetworkCodeAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getCellularGeneration() -> Double {
    // Unknown without CoreTelephony (see header note).
    0
  }

  @objc public func getIsoCountryCode() -> String? { nil }

  @objc public func getCarrierName() -> String? { nil }

  @objc public func getMobileCountryCode() -> String? { nil }

  @objc public func getMobileNetworkCode() -> String? { nil }

  @objc public func getCellularGenerationAsync() -> Any {
    NSNumber(value: getCellularGeneration())
  }

  @objc public func getIsoCountryCodeAsync() -> Any {
    if let value = getIsoCountryCode() { return value }
    return NSNull()
  }

  @objc public func getCarrierNameAsync() -> Any {
    if let value = getCarrierName() { return value }
    return NSNull()
  }

  @objc public func getMobileCountryCodeAsync() -> Any {
    if let value = getMobileCountryCode() { return value }
    return NSNull()
  }

  @objc public func getMobileNetworkCodeAsync() -> Any {
    if let value = getMobileNetworkCode() { return value }
    return NSNull()
  }
}
