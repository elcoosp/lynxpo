// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import AppTrackingTransparency
import Foundation

/// Swift shim for the tracking-transparency module (integration
/// tranche, replacing the legacy ObjC twin). Ported 1:1: status
/// readback, and request blocks on a semaphore until the system
/// dialog answer arrives (the generated spec resolves
/// synchronously). Registration name stays `TrackingTransparency`
/// via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("TrackingTransparency") @interface TrackingTransparency
@objc(TrackingTransparency)
public final class TrackingTransparency: NSObject, TrackingTransparencySpec {

  @objc public static var name: String { "TrackingTransparency" }

  @objc public static var methodLookup: [String: String] {
    [
      "getAuthorizationStatus": "getAuthorizationStatus",
      "requestAuthorization": "requestAuthorization",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getAuthorizationStatus() -> String {
    if #available(iOS 14.0, *) {
      return Self.string(for: ATTrackingManager.trackingAuthorizationStatus)
    }
    return "unavailable"
  }

  @objc public func requestAuthorization() -> String {
    if #available(iOS 14.0, *) {
      let semaphore = DispatchSemaphore(value: 0)
      final class Box {
        var value = "notDetermined"
      }
      let box = Box()
      ATTrackingManager.requestTrackingAuthorization(completionHandler: { status in
        box.value = Self.string(for: status)
        semaphore.signal()
      })
      semaphore.wait()
      return box.value
    }
    return "unavailable"
  }

  @available(iOS 14.0, *)
  private static func string(for status: ATTrackingManager.AuthorizationStatus) -> String {
    switch status {
    case .authorized:
      return "authorized"
    case .denied:
      return "denied"
    case .restricted:
      return "restricted"
    default:
      return "notDetermined"
    }
  }
}
