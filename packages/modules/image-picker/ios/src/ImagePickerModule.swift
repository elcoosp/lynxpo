// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import AVFoundation
import Foundation
import Photos
import UIKit

/// Swift shim for the image-picker module (integration tranche,
/// replacing the legacy ObjC twin). Permission readbacks and
/// fire-and-forget requests are ported 1:1 (the spec resolves
/// synchronously, so the current status is returned and callers
/// re-check after the dialog, as the showcase does). Picker
/// launches keep the legacy honest pending-integration records:
/// presenting a picker whose delegate result cannot be delivered
/// through the synchronous spec would fake a cancellation. The
/// presentation machinery lands with the async result channel.
/// Registration name stays `ImagePickerModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("ImagePickerModule") @interface ImagePickerModule
@objc(ImagePickerModule)
public final class ImagePickerModule: NSObject, ImagePickerModuleSpec {

  @objc public static var name: String { "ImagePickerModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getCameraPermissions": "getCameraPermissions",
      "getMediaLibraryPermissions": "getMediaLibraryPermissions",
      "getCameraPermissionsAsync": "getCameraPermissionsAsync",
      "getMediaLibraryPermissionsAsync": "getMediaLibraryPermissionsAsync",
      "launchImageLibraryAsync": "launchImageLibraryAsync",
      "launchCameraAsync": "launchCameraAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getCameraPermissions() -> Any {
    let status = AVCaptureDevice.authorizationStatus(for: .video)
    return Self.permissionDict(
      status: Self.cameraStatusString(status),
      granted: status == .authorized)
  }

  @objc public func getMediaLibraryPermissions() -> Any {
    let status = Self.photoAuthorizationStatus
    return Self.permissionDict(
      status: Self.photoStatusString(status),
      granted: Self.photoGranted(status))
  }

  @objc public func getCameraPermissionsAsync() -> Any {
    let status = AVCaptureDevice.authorizationStatus(for: .video)
    if status == .notDetermined {
      AVCaptureDevice.requestAccess(for: .video) { _ in }
    }
    return Self.permissionDict(
      status: Self.cameraStatusString(status),
      granted: status == .authorized)
  }

  @objc public func getMediaLibraryPermissionsAsync() -> Any {
    let status = Self.photoAuthorizationStatus
    if status == .notDetermined {
      if #available(iOS 14.0, *) {
        PHPhotoLibrary.requestAuthorization(for: .readWrite) { _ in }
      }
    }
    return Self.permissionDict(
      status: Self.photoStatusString(status),
      granted: Self.photoGranted(status))
  }

  @objc public func launchCameraAsync() -> Any {
    [
      "cancelled": true,
      "error": "Camera launch requires async result delivery (pending native integration)",
    ] as [String: Any]
  }

  @objc public func launchImageLibraryAsync() -> Any {
    [
      "cancelled": true,
      "error": "Image picker launch requires async result delivery (pending native integration)",
    ] as [String: Any]
  }

  private static var photoAuthorizationStatus: PHAuthorizationStatus {
    if #available(iOS 14.0, *) {
      return PHPhotoLibrary.authorizationStatus(for: .readWrite)
    }
    return .notDetermined
  }

  private static func photoGranted(_ status: PHAuthorizationStatus) -> Bool {
    if #available(iOS 14.0, *) {
      return status == .authorized || status == .limited
    }
    return status == .authorized
  }

  private static func permissionDict(status: String, granted: Bool) -> [String: Any] {
    [
      "status": status,
      "granted": granted,
      "canAskAgain": !granted,
      "expires": "never",
    ]
  }

  private static func cameraStatusString(_ status: AVAuthorizationStatus) -> String {
    switch status {
    case .authorized:
      return "granted"
    case .denied:
      return "denied"
    case .restricted:
      return "restricted"
    default:
      return "undetermined"
    }
  }

  private static func photoStatusString(_ status: PHAuthorizationStatus) -> String {
    switch status {
    case .authorized:
      return "granted"
    case .denied:
      return "denied"
    case .restricted:
      return "restricted"
    case .limited:
      return "limited"
    default:
      return "undetermined"
    }
  }
}
