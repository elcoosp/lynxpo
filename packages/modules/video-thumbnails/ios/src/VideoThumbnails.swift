// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the video-thumbnails module (integration tranche,
/// replacing the legacy ObjC twin). AVAssetImageGenerator-backed
/// thumbnailing lands with native integration; the legacy stub
/// behavior (empty result, unavailable) is preserved 1:1.
/// Registration name stays `VideoThumbnails` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("VideoThumbnails") @interface VideoThumbnails
@objc(VideoThumbnails)
public final class VideoThumbnails: NSObject, VideoThumbnailsSpec {

  @objc public static var name: String { "VideoThumbnails" }

  @objc public static var methodLookup: [String: String] {
    [
      "thumbnailAsync": "thumbnailAsync:options:",
      "isAvailableAsync": "isAvailableAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func thumbnailAsync(_ source: String, options: String) -> Any {
    _ = source
    _ = options
    return [String: Any]()
  }

  @objc public func isAvailableAsync() -> Bool { false }
}
