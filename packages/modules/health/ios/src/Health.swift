// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the health module (integration tranche,
/// replacing the legacy ObjC twin). HealthKit is unavailable in
/// the simulator showcase; the legacy stub answers (unavailable,
/// empty permissions/records) are preserved 1:1. Registration
/// name stays `Health` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("Health") @interface Health
@objc(Health)
public final class Health: NSObject, HealthSpec {

  @objc public static var name: String { "Health" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "permissionsAsync": "permissionsAsync",
      "requestPermissionsAsync": "requestPermissionsAsync:",
      "recordsAsync": "recordsAsync:",
      "writeRecordsAsync": "writeRecordsAsync:",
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

  @objc public func permissionsAsync() -> Any {
    [String: Any]()
  }

  @objc public func requestPermissionsAsync(_ permissions: String) -> Any {
    _ = permissions
    return [String: Any]()
  }

  @objc public func recordsAsync(_ options: String) -> Any {
    _ = options
    return [Any]()
  }

  @objc public func writeRecordsAsync(_ records: String) -> Any {
    _ = records
    return [String: Any]()
  }
}
