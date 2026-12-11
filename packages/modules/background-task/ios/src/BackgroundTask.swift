// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the background-task module (integration tranche,
/// replacing the legacy ObjC twin). BGTaskScheduler-backed tasks
/// land with native integration; the legacy stub behavior
/// (unavailable, nothing registered) is preserved 1:1.
/// Registration name stays `BackgroundTask` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("BackgroundTask") @interface BackgroundTask
@objc(BackgroundTask)
public final class BackgroundTask: NSObject, BackgroundTaskSpec {

  @objc public static var name: String { "BackgroundTask" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "registerTaskAsync": "registerTaskAsync:options:",
      "unregisterTaskAsync": "unregisterTaskAsync:",
      "getStatus": "getStatus",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailableAsync() -> Bool { false }

  @objc public func registerTaskAsync(_ taskName: String, options: String) -> Bool {
    _ = taskName
    _ = options
    return false
  }

  @objc public func unregisterTaskAsync(_ taskName: String) -> Bool {
    _ = taskName
    return false
  }

  @objc public func getStatus() -> Any {
    [String: Any]()
  }
}
