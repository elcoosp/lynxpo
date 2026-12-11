// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the updates module (integration tranche,
/// replacing the legacy ObjC twin). No remote update config is
/// wired in this host, so the legacy stub records are preserved
/// 1:1 (no update available, manual check only). Registration name
/// stays `UpdatesModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("UpdatesModule") @interface UpdatesModule
@objc(UpdatesModule)
public final class UpdatesModule: NSObject, UpdatesModuleSpec {

  @objc public static var name: String { "UpdatesModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getNativeStateAsync": "getNativeStateAsync",
      "checkForUpdateAsync": "checkForUpdateAsync",
      "fetchUpdateAsync": "fetchUpdateAsync",
      "isUpdateAvailableAsync": "isUpdateAvailableAsync",
      "reloadAsync": "reloadAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getNativeStateAsync() -> Any {
    [
      "isUpdateAvailable": false,
      "isEmergencyUpdate": false,
      "isRollback": false,
      "checkAutomatically": true,
      "updateId": "",
      "createdAt": 0,
    ] as [String: Any]
  }

  @objc public func checkForUpdateAsync() -> Any {
    ["isAvailable": false, "reason": "no-remote-config"] as [String: Any]
  }

  @objc public func fetchUpdateAsync() -> Any {
    ["isNew": false, "manifest": NSNull(), "error": NSNull()] as [String: Any]
  }

  @objc public func isUpdateAvailableAsync() -> Any {
    NSNumber(value: false)
  }

  @objc public func reloadAsync() -> Any {
    // No-op: the host reloads via its own mechanism.
    NSNull()
  }
}
