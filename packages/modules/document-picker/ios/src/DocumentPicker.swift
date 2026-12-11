// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the document-picker module (integration tranche,
/// replacing the legacy ObjC twin). The picker presentation result
/// is asynchronous; until the async result channel lands with
/// native integration this keeps the legacy stub behavior (empty
/// result, unavailable) ported 1:1. Registration name stays
/// `DocumentPicker` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("DocumentPicker") @interface DocumentPicker
@objc(DocumentPicker)
public final class DocumentPicker: NSObject, DocumentPickerSpec {

  @objc public static var name: String { "DocumentPicker" }

  @objc public static var methodLookup: [String: String] {
    [
      "documentAsync": "documentAsync:",
      "isAvailableAsync": "isAvailableAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func documentAsync(_ options: String) -> Any {
    _ = options
    return [String: Any]()
  }

  @objc public func isAvailableAsync() -> Bool { false }
}
