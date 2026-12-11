// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import CoreMotion
import Foundation

/// Swift shim for the pedometer module (integration tranche, M8
/// module authored without a legacy twin). Availability and step
/// counts talk to `CMPedometer` directly (the historical query
/// resolves synchronously via a bounded semaphore wait); step
/// events land with the native event bridge, so listener
/// registration is a no-op for now. Registration name stays
/// `PedometerModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("PedometerModule") @interface PedometerModule
@objc(PedometerModule)
public final class PedometerModule: NSObject, PedometerModuleSpec {

  @objc public static var name: String { "PedometerModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "getStepCountAsync": "getStepCountAsync:endDate:",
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
    NSNumber(value: CMPedometer.isStepCountingAvailable())
  }

  @objc public func getStepCountAsync(_ startDate: String, endDate: String) -> Any {
    guard CMPedometer.isStepCountingAvailable(),
          let start = Self.parseDate(startDate),
          let end = Self.parseDate(endDate), end > start else {
      return ["steps": 0] as [String: Any]
    }
    let semaphore = DispatchSemaphore(value: 0)
    final class Box {
      var steps = 0
    }
    let box = Box()
    CMPedometer().queryPedometerData(from: start, to: end) { data, _ in
      box.steps = data?.numberOfSteps.intValue ?? 0
      semaphore.signal()
    }
    _ = semaphore.wait(timeout: .now() + 5)
    return ["steps": box.steps] as [String: Any]
  }

  @objc public func getPermissionsAsync() -> Any {
    Self.permissionSnapshot
  }

  @objc public func requestPermissionsAsync() -> Any {
    // CMPedometer has no standalone request API; querying prompts
    // the system the first time. Fire a one-day query when
    // undetermined and report the current snapshot.
    if CMPedometer.authorizationStatus() == .notDetermined {
      let now = Date()
      CMPedometer().queryPedometerData(
        from: now.addingTimeInterval(-86_400), to: now) { _, _ in }
    }
    return Self.permissionSnapshot
  }

  @objc public func addListener(_ eventName: String) {
    _ = eventName
  }

  @objc public func removeListeners(_ count: Double) {
    _ = count
  }

  private static var permissionSnapshot: [String: Any] {
    let status = CMPedometer.authorizationStatus()
    let granted = status == .authorized
    let statusString: String
    switch status {
    case .authorized:
      statusString = "granted"
    case .denied, .restricted:
      statusString = "denied"
    default:
      statusString = "undetermined"
    }
    return [
      "status": statusString,
      "granted": granted,
      "canAskAgain": status != .denied,
    ]
  }

  private static func parseDate(_ value: String) -> Date? {
    ISO8601DateFormatter().date(from: value)
      ?? (Double(value).map { Date(timeIntervalSince1970: $0 / 1000) })
  }
}
