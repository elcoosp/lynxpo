// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the asset module (integration tranche, replacing
/// the legacy ObjC twin). Ported 1:1: scheme-stripped filesystem
/// existence/size/name/`file://` URI reporting. Registration name
/// stays `Asset` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("Asset") @interface Asset
@objc(Asset)
public final class Asset: NSObject, AssetSpec {

  @objc public static var name: String { "Asset" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "assetInfoAsync": "assetInfoAsync:",
      "localUriAsync": "localUriAsync:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailableAsync() -> Bool { true }

  @objc public func assetInfoAsync(_ uri: String) -> Any {
    let path = Self.stripScheme(uri)
    let fileManager = FileManager.default
    var isDirectory: ObjCBool = false
    let exists = fileManager.fileExists(atPath: path, isDirectory: &isDirectory)
    if !exists {
      return [
        "exists": false,
        "size": 0,
        "name": (path as NSString).lastPathComponent,
        "localUri": "",
        "source": "unknown",
      ] as [String: Any]
    }
    let attrs = try? fileManager.attributesOfItem(atPath: path)
    let size = (attrs?[.size] as? NSNumber)?.intValue ?? 0
    return [
      "exists": true,
      "size": size,
      "name": (path as NSString).lastPathComponent,
      "localUri": "file://" + path,
      "source": "filesystem",
    ] as [String: Any]
  }

  @objc public func localUriAsync(_ uri: String) -> String {
    let path = Self.stripScheme(uri)
    var isDirectory: ObjCBool = false
    if FileManager.default.fileExists(atPath: path, isDirectory: &isDirectory) {
      return "file://" + path
    }
    return ""
  }

  private static func stripScheme(_ uri: String) -> String {
    if let range = uri.range(of: "://") {
      return String(uri[range.upperBound...])
    }
    return uri
  }
}
