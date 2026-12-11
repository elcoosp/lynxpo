// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the sharing module (integration tranche,
/// replacing the legacy ObjC twin). The legacy iOS twin was a no-op
/// stub (no share-sheet presentation); that behavior is preserved
/// 1:1 until native integration wires UIActivityViewController.
/// Registration name stays `Sharing` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("Sharing") @interface Sharing
@objc(Sharing)
public final class Sharing: NSObject, SharingSpec {

  @objc public static var name: String { "Sharing" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailable": "isAvailable",
      "shareAsync": "shareAsync:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailable() -> Bool { false }

  @objc public func shareAsync(_ url: String) {
    _ = url
  }
}
