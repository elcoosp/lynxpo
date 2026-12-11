// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the print module (integration tranche, replacing
/// the legacy ObjC twin). UIPrintInteractionController presentation
/// lands with native integration; the legacy stub behavior
/// (no-op print, empty printer record, unavailable) is preserved
/// 1:1. Registration name stays `Print` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("Print") @interface Print
@objc(Print)
public final class Print: NSObject, PrintSpec {

  @objc public static var name: String { "Print" }

  @objc public static var methodLookup: [String: String] {
    [
      "printAsync": "printAsync:",
      "selectPrinter": "selectPrinter",
      "isAvailable": "isAvailable",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func printAsync(_ uri: String) {
    _ = uri
  }

  @objc public func selectPrinter() -> Any {
    [String: Any]()
  }

  @objc public func isAvailable() -> Bool { false }
}
