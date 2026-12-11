// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the image module (integration tranche, replacing
/// the legacy ObjC twin). The legacy cache stub values (zero size,
/// no prefetch/loading) are preserved 1:1 until image caching lands
/// with native integration. Registration name stays `Image`
/// via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("Image") @interface Image
@objc(Image)
public final class Image: NSObject, ImageSpec {

  @objc public static var name: String { "Image" }

  @objc public static var methodLookup: [String: String] {
    [
      "getCacheSize": "getCacheSize",
      "clearCache": "clearCache",
      "prefetch": "prefetch:",
      "isImageLoading": "isImageLoading:",
      "cancelLoading": "cancelLoading:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getCacheSize() -> Double { 0 }

  @objc public func clearCache() {}

  @objc public func prefetch(_ url: String) -> Bool {
    _ = url
    return false
  }

  @objc public func isImageLoading(_ uri: String) -> Bool {
    _ = uri
    return false
  }

  @objc public func cancelLoading(_ uri: String) {
    _ = uri
  }
}
