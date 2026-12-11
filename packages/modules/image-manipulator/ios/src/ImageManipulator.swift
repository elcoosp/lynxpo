// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the image-manipulator module (integration tranche,
/// replacing the legacy ObjC twin). Image editing lands with native
/// integration; the legacy pending-integration error record and
/// unavailable flag are preserved 1:1. Registration name stays
/// `ImageManipulator` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("ImageManipulator") @interface ImageManipulator
@objc(ImageManipulator)
public final class ImageManipulator: NSObject, ImageManipulatorSpec {

  @objc public static var name: String { "ImageManipulator" }

  @objc public static var methodLookup: [String: String] {
    [
      "manipulateAsync": "manipulateAsync:actions:saveOptions:",
      "isAvailableAsync": "isAvailableAsync:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func manipulateAsync(_ uri: String, actions: String, saveOptions: String) -> Any {
    _ = uri
    _ = actions
    _ = saveOptions
    return [
      "available": false,
      "error": "Image manipulation requires native integration (pending).",
    ] as [String: Any]
  }

  @objc public func isAvailableAsync(_ uri: String) -> Any {
    _ = uri
    return NSNumber(value: false)
  }
}
