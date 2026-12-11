// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit
import UserNotifications

/// Swift shim for the notifications module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1: settings readback
/// blocks briefly on a semaphore (2s budget as legacy), permission
/// request fires when undetermined/denied, badge reads the app icon
/// badge, and the push token stays the empty placeholder until APNs
/// registration lands. Registration name stays
/// `NotificationsModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("NotificationsModule") @interface NotificationsModule
@objc(NotificationsModule)
public final class NotificationsModule: NSObject, NotificationsModuleSpec {

  @objc public static var name: String { "NotificationsModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "permissionsAsync": "permissionsAsync",
      "requestPermission": "requestPermission",
      "isDeviceRegisteredForRemoteMessages": "isDeviceRegisteredForRemoteMessages",
      "badgeCountAsync": "badgeCountAsync",
      "devicePushTokenAsync": "devicePushTokenAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func permissionsAsync() -> Any {
    let center = UNUserNotificationCenter.current()
    let semaphore = DispatchSemaphore(value: 0)
    final class Box {
      var value: [String: Any]?
    }
    let box = Box()
    center.getNotificationSettings { settings in
      let status = settings.authorizationStatus
      let granted = status == .authorized || status == .provisional
      let statusString: String
      switch status {
      case .authorized, .provisional:
        statusString = "granted"
      case .denied:
        statusString = "denied"
      default:
        statusString = "undetermined"
      }
      box.value = [
        "status": statusString,
        "granted": granted,
        "canAskAgain": status != .denied,
      ]
      semaphore.signal()
    }
    _ = semaphore.wait(timeout: .now() + 2)
    return box.value ?? ["status": "undetermined", "granted": false, "canAskAgain": true] as [String: Any]
  }

  @objc public func requestPermission() {
    let center = UNUserNotificationCenter.current()
    center.getNotificationSettings { settings in
      let status = settings.authorizationStatus
      if status == .authorized || status == .provisional { return }
      center.requestAuthorization(options: [.alert, .sound, .badge]) { _, _ in }
    }
  }

  @objc public func isDeviceRegisteredForRemoteMessages() -> Bool { true }

  @objc public func badgeCountAsync() -> Any {
    NSNumber(value: UIApplication.shared.applicationIconBadgeNumber)
  }

  @objc public func devicePushTokenAsync() -> Any {
    // APNs token is only available after registration; no token is
    // registered in this host, so the legacy empty placeholder stays.
    ["data": ""]
  }
}
