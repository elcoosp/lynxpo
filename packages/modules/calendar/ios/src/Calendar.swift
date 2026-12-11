// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import EventKit
import Foundation

/// Swift shim for the calendar module (integration tranche,
/// replacing the legacy ObjC twin). Calendar listing is ported
/// 1:1 from EventKit; events/permissions/creation keep the legacy
/// stub answers until the EventKit flows land with native
/// integration. Registration name stays `Calendar` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("Calendar") @interface Calendar
@objc(Calendar)
public final class Calendar: NSObject, CalendarSpec {

  @objc public static var name: String { "Calendar" }

  @objc public static var methodLookup: [String: String] {
    [
      "getCalendars": "getCalendars",
      "getEvents": "getEvents:endDate:",
      "requestPermissions": "requestPermissions",
      "getPermissions": "getPermissions",
      "createEvent": "createEvent:startDate:endDate:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getCalendars() -> Any {
    let store = EKEventStore()
    return store.calendars(for: .event).map { calendar -> [String: Any] in
      [
        "id": calendar.calendarIdentifier,
        "title": calendar.title,
        "allowsModifications": calendar.allowsContentModifications,
      ]
    }
  }

  @objc public func getEvents(_ startDate: String, endDate: String) -> Any {
    _ = startDate
    _ = endDate
    return [Any]()
  }

  @objc public func requestPermissions() -> Any { Self.undetermined }

  @objc public func getPermissions() -> Any { Self.undetermined }

  @objc public func createEvent(_ title: String, startDate: String, endDate: String) -> String {
    _ = title
    _ = startDate
    _ = endDate
    return ""
  }

  private static var undetermined: [String: Any] {
    ["status": "undetermined", "granted": false]
  }
}
