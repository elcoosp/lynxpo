// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit
import UserNotifications

/// Swift shim for the local-notifications module (integration
/// tranche, M8 module authored without a legacy twin). Scheduling
/// talks to `UNUserNotificationCenter` directly: the request
/// arrives as a JSON string (bridge shape from the facade), and a
/// trigger date (`triggerDate`/`fireDate`/`date`, ISO 8601) becomes
/// a calendar trigger; without one the notification is delivered
/// immediately. Registration name stays `LocalNotificationsModule`
/// via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("LocalNotificationsModule") @interface LocalNotificationsModule
@objc(LocalNotificationsModule)
public final class LocalNotificationsModule: NSObject, LocalNotificationsModuleSpec {

  @objc public static var name: String { "LocalNotificationsModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "scheduleNotificationAsync": "scheduleNotificationAsync:",
      "cancelScheduledNotificationAsync": "cancelScheduledNotificationAsync:",
      "cancelAllScheduledNotificationsAsync": "cancelAllScheduledNotificationsAsync",
      "getAllScheduledNotificationsAsync": "getAllScheduledNotificationsAsync",
      "getNextTriggerDateAsync": "getNextTriggerDateAsync:",
      "getBadgeCountAsync": "getBadgeCountAsync",
      "setBadgeCountAsync": "setBadgeCountAsync:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func scheduleNotificationAsync(_ request: String) -> Any {
    let parsed = Self.parseRequest(request)
    let content = UNMutableNotificationContent()
    content.title = parsed.title
    content.body = parsed.body
    if let badge = parsed.badge {
      content.badge = NSNumber(value: badge)
    }
    let trigger: UNCalendarNotificationTrigger? = parsed.date.map { date in
      let components = Calendar.current.dateComponents(
        [.year, .month, .day, .hour, .minute, .second], from: date)
      return UNCalendarNotificationTrigger(dateMatching: components, repeats: false)
    }
    let notificationRequest = UNNotificationRequest(
      identifier: parsed.identifier, content: content, trigger: trigger)
    UNUserNotificationCenter.current().add(notificationRequest) { _ in }
    return parsed.identifier
  }

  @objc public func cancelScheduledNotificationAsync(_ identifier: String) -> Any {
    UNUserNotificationCenter.current()
      .removePendingNotificationRequests(withIdentifiers: [identifier])
    return NSNull()
  }

  @objc public func cancelAllScheduledNotificationsAsync() -> Any {
    UNUserNotificationCenter.current().removeAllPendingNotificationRequests()
    return NSNull()
  }

  @objc public func getAllScheduledNotificationsAsync() -> Any {
    let semaphore = DispatchSemaphore(value: 0)
    final class Box {
      var requests: [UNNotificationRequest] = []
    }
    let box = Box()
    UNUserNotificationCenter.current().getPendingNotificationRequests { requests in
      box.requests = requests
      semaphore.signal()
    }
    _ = semaphore.wait(timeout: .now() + 2)
    return box.requests.map { request -> [String: Any] in
      [
        "identifier": request.identifier,
        "title": request.content.title,
        "body": request.content.body,
      ]
    }
  }

  @objc public func getNextTriggerDateAsync(_ trigger: String) -> Any {
    // A parseable ISO 8601 trigger date is its own next fire date;
    // anything else has no computable next date yet.
    if Self.parseDate(trigger) != nil {
      return trigger
    }
    return NSNull()
  }

  @objc public func getBadgeCountAsync() -> Any {
    NSNumber(value: UIApplication.shared.applicationIconBadgeNumber)
  }

  @objc public func setBadgeCountAsync(_ count: Double) -> Any {
    let value = Int(count)
    if #available(iOS 17.0, *) {
      UNUserNotificationCenter.current().setBadgeCount(value) { _ in }
    } else {
      UIApplication.shared.applicationIconBadgeNumber = value
    }
    return NSNumber(value: true)
  }

  private struct ParsedRequest {
    var identifier: String
    var title: String
    var body: String
    var badge: Int?
    var date: Date?
  }

  private static func parseRequest(_ request: String) -> ParsedRequest {
    var identifier = UUID().uuidString
    var title = ""
    var body = ""
    var badge: Int?
    var date: Date?
    if let data = request.data(using: .utf8),
       let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any] {
      identifier = object["identifier"] as? String
        ?? object["id"] as? String
        ?? identifier
      title = object["title"] as? String ?? ""
      body = object["body"] as? String
        ?? object["message"] as? String
        ?? ""
      badge = object["badge"] as? Int
      if let dateString = object["triggerDate"] as? String
          ?? object["fireDate"] as? String
          ?? object["date"] as? String {
        date = parseDate(dateString)
      }
    }
    return ParsedRequest(
      identifier: identifier, title: title, body: body, badge: badge, date: date)
  }

  private static func parseDate(_ value: String) -> Date? {
    ISO8601DateFormatter().date(from: value)
  }
}
