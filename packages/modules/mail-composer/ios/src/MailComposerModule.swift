// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the mail-composer module (integration tranche,
/// replacing the legacy ObjC twin). Availability is the legacy
/// `mailto:` canOpenURL check; composing builds and opens the
/// `mailto:` URL exactly as the legacy (unregistered) compose path
/// did. Registration name stays `MailComposerModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("MailComposerModule") @interface MailComposerModule
@objc(MailComposerModule)
public final class MailComposerModule: NSObject, MailComposerModuleSpec {

  @objc public static var name: String { "MailComposerModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailable": "isAvailable",
      "getClients": "getClients",
      "isAvailableAsync": "isAvailableAsync",
      "getClientsAsync": "getClientsAsync",
      "composeAsync": "composeAsync:body:recipients:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailable() -> Bool {
    guard let url = URL(string: "mailto:") else { return false }
    return UIApplication.shared.canOpenURL(url)
  }

  @objc public func getClients() -> Any {
    [Any]()
  }

  @objc public func isAvailableAsync() -> Any {
    NSNumber(value: isAvailable())
  }

  @objc public func getClientsAsync() -> Any {
    getClients()
  }

  @objc public func composeAsync(_ subject: String, body: String, recipients: String) -> Any {
    var urlString = "mailto:"
    if !recipients.isEmpty {
      urlString = "mailto:" + recipients
    }
    var parts: [String] = []
    if !subject.isEmpty { parts.append("subject=" + subject) }
    if !body.isEmpty { parts.append("body=" + body) }
    if !parts.isEmpty {
      urlString += "?" + parts.joined(separator: "&")
    }
    if let encoded = urlString.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed),
       let url = URL(string: encoded) {
      UIApplication.shared.open(url, options: [:], completionHandler: nil)
    }
    return NSNull()
  }
}
