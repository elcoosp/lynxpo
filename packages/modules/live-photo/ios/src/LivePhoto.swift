// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the live-photo module (integration tranche,
/// replacing the legacy ObjC twin). Saving a Live Photo requires
/// presenting the Photos UI picker, which lands with native
/// integration; the legacy availability check, extension sniff,
/// and explanatory record are preserved 1:1. Registration name
/// stays `LivePhoto` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("LivePhoto") @interface LivePhoto
@objc(LivePhoto)
public final class LivePhoto: NSObject, LivePhotoSpec {

  @objc public static var name: String { "LivePhoto" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "isLivePhotoAsync": "isLivePhotoAsync:",
      "saveLivePhotoAsync": "saveLivePhotoAsync:photo:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailableAsync() -> Any {
    NSNumber(value: true)
  }

  @objc public func isLivePhotoAsync(_ path: String) -> Any {
    let ext = (path as NSString).pathExtension.lowercased()
    return NSNumber(value: ext == "livp" || ext == "mov")
  }

  @objc public func saveLivePhotoAsync(_ video: String, photo: String) -> Any {
    [
      "available": true,
      "video": video,
      "photo": photo,
      "saved": false,
      "note": "Live Photo save requires presenting the Photos UI picker (PHPickerViewController).",
    ] as [String: Any]
  }
}
