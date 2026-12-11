// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the receive-sharing module (integration tranche,
/// replacing the legacy ObjC twin). Preserves the legacy behavior
/// 1:1: the initial intent is read from the shared-defaults bridge
/// key written by the host, none is present in this build.
/// Registration name stays `ReceiveSharingModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("ReceiveSharingModule") @interface ReceiveSharingModule
@objc(ReceiveSharingModule)
public final class ReceiveSharingModule: NSObject, ReceiveSharingModuleSpec {

  @objc public static var name: String { "ReceiveSharingModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getInitialIntentAsync": "getInitialIntentAsync",
      "hasIntentAsync": "hasIntentAsync",
      "addListener": "addListener:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getInitialIntentAsync() -> Any {
    if let intent = UserDefaults.standard.object(forKey: "lynxpo_share_intent") as? [String: Any] {
      return intent
    }
    return NSNull()
  }

  @objc public func hasIntentAsync() -> Bool { false }

  @objc public func addListener(_ event: String) -> Any {
    _ = event
    return NSNull()
  }
}
