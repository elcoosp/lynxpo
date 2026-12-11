// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the task-manager module (integration tranche,
/// replacing the legacy ObjC twin). The legacy registry stub
/// (nothing registered) is preserved 1:1; BGTaskScheduler-backed
/// registry lands with native integration. Registration name stays
/// `TaskManager` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("TaskManager") @interface TaskManager
@objc(TaskManager)
public final class TaskManager: NSObject, TaskManagerSpec {

  @objc public static var name: String { "TaskManager" }

  @objc public static var methodLookup: [String: String] {
    [
      "isTaskRegistered": "isTaskRegistered:",
      "getRegisteredTasks": "getRegisteredTasks",
      "unregisterTaskAsync": "unregisterTaskAsync:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isTaskRegistered(_ taskName: String) -> Bool {
    _ = taskName
    return false
  }

  @objc public func getRegisteredTasks() -> Any {
    [String]()
  }

  @objc public func unregisterTaskAsync(_ taskName: String) {
    _ = taskName
  }
}
