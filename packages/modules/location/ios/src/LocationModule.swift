// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import CoreLocation
import Foundation

/// Swift shim for the location module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1 against
/// CLLocationManager: provider/permission status, fire-and-forget
/// request (the manager is intentionally not retained, as legacy),
/// and the last known fix or the zero/-1 sentinel. Registration
/// name stays `LocationModule` via `@objc`.
@objc(LocationModule)
public final class LocationModule: NSObject, LocationModuleSpec {
  @objc public func providerStatus() -> Any {
    let servicesEnabled = CLLocationManager.locationServicesEnabled()
    let authorized = Self.isAuthorized(CLLocationManager().authorizationStatus)
    return [
      "locationServicesEnabled": servicesEnabled,
      "gpsAvailable": servicesEnabled,
      "networkAvailable": servicesEnabled,
      "authorized": authorized,
    ] as [String: Any]
  }

  @objc public func permissionsAsync() -> Any {
    let status = CLLocationManager().authorizationStatus
    let granted = Self.isAuthorized(status)
    let statusString: String
    switch status {
    case .denied, .restricted:
      statusString = "denied"
    default:
      statusString = granted ? "granted" : "undetermined"
    }
    return [
      "status": statusString,
      "granted": granted,
      "canAskAgain": status != .denied,
    ] as [String: Any]
  }

  @objc public func requestPermission() {
    let manager = CLLocationManager()
    if Self.isAuthorized(manager.authorizationStatus) { return }
    manager.requestWhenInUseAuthorization()
  }

  @objc public func currentPositionAsync() -> Any {
    let manager = CLLocationManager()
    guard Self.isAuthorized(manager.authorizationStatus), let loc = manager.location else {
      return ["latitude": 0, "longitude": 0, "accuracy": -1] as [String: Any]
    }
    return [
      "latitude": loc.coordinate.latitude,
      "longitude": loc.coordinate.longitude,
      "accuracy": loc.horizontalAccuracy,
    ] as [String: Any]
  }

  private static func isAuthorized(_ status: CLAuthorizationStatus) -> Bool {
    status == .authorizedWhenInUse || status == .authorizedAlways
  }
}
