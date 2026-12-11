// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import Photos

/// Swift shim for the media-library module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1 against PHPhotoLibrary
/// (status readback, fire-and-forget request, album/asset counts).
/// The pre-iOS-14 access-level APIs are deprecated upstream, so on
/// those systems the status reads as undetermined. Registration
/// name stays `MediaLibraryModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("MediaLibraryModule") @interface MediaLibraryModule
@objc(MediaLibraryModule)
public final class MediaLibraryModule: NSObject, MediaLibraryModuleSpec {

  @objc public static var name: String { "MediaLibraryModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "permissionsAsync": "permissionsAsync",
      "requestPermission": "requestPermission",
      "albumsAsync": "albumsAsync",
      "assetsAsync": "assetsAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func permissionsAsync() -> Any {
    let status = Self.authorizationStatus
    let granted = status == .authorized
    let statusString: String
    switch status {
    case .authorized:
      statusString = "granted"
    case .denied, .restricted:
      statusString = "denied"
    default:
      statusString = "undetermined"
    }
    return ["status": statusString, "granted": granted] as [String: Any]
  }

  @objc public func requestPermission() {
    if Self.authorizationStatus == .authorized { return }
    if #available(iOS 14.0, *) {
      PHPhotoLibrary.requestAuthorization(for: .readWrite) { _ in
        // The next permissionsAsync() call reflects the new status.
      }
    }
  }

  @objc public func albumsAsync() -> Any {
    var albums: [[String: Any]] = []
    let result = PHAssetCollection.fetchAssetCollections(
      with: .album, subtype: .any, options: nil)
    result.enumerateObjects { collection, _, _ in
      let assets = PHAsset.fetchAssets(in: collection, options: nil)
      albums.append([
        "title": collection.localizedTitle ?? "",
        "assetCount": assets.count,
      ])
    }
    return albums
  }

  @objc public func assetsAsync() -> Any {
    let result = PHAsset.fetchAssets(with: .image, options: nil)
    return ["totalCount": result.count, "hasNextPage": false] as [String: Any]
  }

  private static var authorizationStatus: PHAuthorizationStatus {
    if #available(iOS 14.0, *) {
      return PHPhotoLibrary.authorizationStatus(for: .readWrite)
    }
    return .notDetermined
  }
}
