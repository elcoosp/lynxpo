// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the background-fetch module (integration tranche,
/// replacing the legacy ObjC twin). BGTaskScheduler registration
/// lands with native integration; the legacy stub behavior (status
/// 0, no-op register/unregister) is preserved 1:1. Registration
/// name stays `BackgroundFetch` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("BackgroundFetch") @interface BackgroundFetch
@objc(BackgroundFetch)
public final class BackgroundFetch: NSObject, BackgroundFetchSpec {

  @objc public static var name: String { "BackgroundFetch" }

  @objc public static var methodLookup: [String: String] {
    [
      "getStatus": "getStatus",
      "registerTaskAsync": "registerTaskAsync:",
      "unregisterTaskAsync": "unregisterTaskAsync:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getStatus() -> Any {
    ["status": 0]
  }

  @objc public func registerTaskAsync(_ taskName: String) {
    _ = taskName
  }

  @objc public func unregisterTaskAsync(_ taskName: String) {
    _ = taskName
  }
}
