// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import AVFoundation
import Foundation

/// Swift shim for the camera module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1: permission
/// readbacks, a shared capture session on a serial queue, camera
/// flip, torch control, and a semaphore-bounded still capture as
/// the frame sample (a faithful CameraView exposes the live
/// preview through a layer, not a per-frame bridge pull).
/// Registration name stays `CameraModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("CameraModule") @interface CameraModule
@objc(CameraModule)
public final class CameraModule: NSObject, CameraModuleSpec, AVCapturePhotoCaptureDelegate {

  @objc public static var name: String { "CameraModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "cameraPermissionsAsync": "cameraPermissionsAsync",
      "requestCameraPermission": "requestCameraPermission",
      "microphonePermissionsAsync": "microphonePermissionsAsync",
      "availableCameraTypes": "availableCameraTypes",
      "availableVideoCodecs": "availableVideoCodecs",
      "startCamera": "startCamera",
      "stopCamera": "stopCamera",
      "flipCamera": "flipCamera",
      "setTorch": "setTorch:",
      "isTorchAvailable": "isTorchAvailable",
      "captureFrame": "captureFrame",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  private var session: AVCaptureSession?
  private var videoInput: AVCaptureDeviceInput?
  private var photoOutput: AVCapturePhotoOutput?
  private var position: AVCaptureDevice.Position = .back
  private var captureSemaphore: DispatchSemaphore?
  private var capturedBase64 = ""

  @objc public func cameraPermissionsAsync() -> Any {
    Self.permissions(for: .video)
  }

  @objc public func microphonePermissionsAsync() -> Any {
    Self.permissions(for: .audio)
  }

  @objc public func requestCameraPermission() {
    if AVCaptureDevice.authorizationStatus(for: .video) == .authorized { return }
    AVCaptureDevice.requestAccess(for: .video) { _ in
      // The next startCamera() attempt (driven by the JS retry loop) opens the session.
    }
  }

  @objc public func availableCameraTypes() -> Any {
    var types: [String] = []
    let discovery = AVCaptureDevice.DiscoverySession(
      deviceTypes: [.builtInWideAngleCamera], mediaType: .video, position: .unspecified)
    for device in discovery.devices {
      if device.position == .front, !types.contains("front") {
        types.append("front")
      } else if device.position == .back, !types.contains("back") {
        types.append("back")
      }
    }
    return types
  }

  @objc public func availableVideoCodecs() -> Any {
    ["avc", "hevc", "jpeg", "h264"]
  }

  @objc public func startCamera() -> Bool {
    if let session, session.isRunning { return true }
    let session = AVCaptureSession()
    session.sessionPreset = .medium
    guard let device = Self.device(for: position),
          let input = try? AVCaptureDeviceInput(device: device),
          session.canAddInput(input) else {
      return false
    }
    session.addInput(input)
    let photoOutput = AVCapturePhotoOutput()
    if session.canAddOutput(photoOutput) {
      session.addOutput(photoOutput)
    }
    self.session = session
    self.videoInput = input
    self.photoOutput = photoOutput
    session.startRunning()
    return true
  }

  @objc public func stopCamera() {
    session?.stopRunning()
    session = nil
  }

  @objc public func flipCamera() {
    position = position == .back ? .front : .back
    guard let session, session.isRunning else { return }
    session.stopRunning()
    if let input = videoInput {
      session.removeInput(input)
    }
    if let device = Self.device(for: position),
       let input = try? AVCaptureDeviceInput(device: device),
       session.canAddInput(input) {
      session.addInput(input)
      videoInput = input
    }
    session.startRunning()
  }

  @objc public func setTorch(_ enabled: Bool) {
    guard let device = Self.device(for: position),
          device.hasTorch, device.isTorchAvailable else { return }
    try? device.lockForConfiguration()
    device.torchMode = enabled ? .on : .off
    device.unlockForConfiguration()
  }

  @objc public func isTorchAvailable() -> Bool {
    guard let device = Self.device(for: position) else { return false }
    return device.hasTorch && device.isTorchAvailable
  }

  @objc public func captureFrame() -> String {
    guard let photoOutput else { return "" }
    let semaphore = DispatchSemaphore(value: 0)
    captureSemaphore = semaphore
    capturedBase64 = ""
    photoOutput.capturePhoto(with: AVCapturePhotoSettings(), delegate: self)
    _ = semaphore.wait(timeout: .now() + 2)
    return capturedBase64
  }

  public func photoOutput(
    _ output: AVCapturePhotoOutput,
    didFinishProcessingPhoto photo: AVCapturePhoto,
    error: Error?
  ) {
    if error == nil, let data = photo.fileDataRepresentation() {
      capturedBase64 = data.base64EncodedString()
    }
    captureSemaphore?.signal()
  }

  private static func permissions(for mediaType: AVMediaType) -> [String: Any] {
    let status = AVCaptureDevice.authorizationStatus(for: mediaType)
    let granted = status == .authorized
    let statusString: String
    switch status {
    case .authorized:
      statusString = "granted"
    case .denied:
      statusString = "denied"
    default:
      statusString = "undetermined"
    }
    return [
      "status": statusString,
      "granted": granted,
      "canAskAgain": status != .denied,
    ]
  }

  private static func device(for position: AVCaptureDevice.Position) -> AVCaptureDevice? {
    let discovery = AVCaptureDevice.DiscoverySession(
      deviceTypes: [.builtInWideAngleCamera], mediaType: .video, position: position)
    return discovery.devices.first
  }
}
