// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the clipboard module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1 against the general
/// pasteboard. Registration name stays `ClipboardModule` via
/// `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("ClipboardModule") @interface ClipboardModule
@objc(ClipboardModule)
public final class ClipboardModule: NSObject, ClipboardModuleSpec {

  @objc public static var name: String { "ClipboardModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getString": "getString",
      "hasString": "hasString",
      "getStringAsync": "getStringAsync",
      "setStringAsync": "setStringAsync:",
      "hasStringAsync": "hasStringAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getString() -> String? {
    UIPasteboard.general.string ?? ""
  }

  @objc public func hasString() -> Bool {
    (UIPasteboard.general.string?.count ?? 0) > 0
  }

  @objc public func getStringAsync() -> Any {
    getString() ?? ""
  }

  @objc public func setStringAsync(_ text: String) -> Any {
    UIPasteboard.general.string = text
    return NSNull()
  }

  @objc public func hasStringAsync() -> Any {
    NSNumber(value: hasString())
  }
}
