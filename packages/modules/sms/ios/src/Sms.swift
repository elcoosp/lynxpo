// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the sms module (integration tranche, replacing
/// the legacy ObjC twin). The legacy iOS twin was a no-op stub
/// (MFMessageComposeViewController presentation lands with native
/// integration); preserved 1:1. Registration name stays `Sms`
/// via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("Sms") @interface Sms
@objc(Sms)
public final class Sms: NSObject, SmsSpec {

  @objc public static var name: String { "Sms" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailable": "isAvailable",
      "sendSMS": "sendSMS:message:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailable() -> Bool { false }

  @objc public func sendSMS(_ addresses: Any, message: String) {
    _ = addresses
    _ = message
  }
}
