// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import AVFoundation
import Foundation

/// Swift shim for the audio-recorder module (integration tranche,
/// M8 module authored without a legacy twin). Interim AVFoundation
/// recorder: microphone permission readback/request (fire-and-
/// forget, current status returned), AAC recording to a unique
/// temp file, pause/resume via the recorder, and stop returning
/// the file URL string. Registration name stays
/// `AudioRecorderModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("AudioRecorderModule") @interface AudioRecorderModule
@objc(AudioRecorderModule)
public final class AudioRecorderModule: NSObject, AudioRecorderModuleSpec {

  @objc public static var name: String { "AudioRecorderModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "getPermissionsAsync": "getPermissionsAsync",
      "requestPermissionsAsync": "requestPermissionsAsync",
      "startRecordingAsync": "startRecordingAsync:",
      "pauseRecordingAsync": "pauseRecordingAsync",
      "resumeRecordingAsync": "resumeRecordingAsync",
      "stopRecordingAsync": "stopRecordingAsync",
      "getStatusAsync": "getStatusAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  private var recorder: AVAudioRecorder?
  private var recordingURL: URL?

  @objc public func isAvailableAsync() -> Any {
    NSNumber(value: true)
  }

  @objc public func getPermissionsAsync() -> Any {
    Self.permissionSnapshot
  }

  @objc public func requestPermissionsAsync() -> Any {
    if AVAudioSession.sharedInstance().recordPermission == .undetermined {
      AVAudioSession.sharedInstance().requestRecordPermission { _ in }
    }
    return Self.permissionSnapshot
  }

  @objc public func startRecordingAsync(_ options: String) -> Any {
    _ = options
    let session = AVAudioSession.sharedInstance()
    try? session.setCategory(.playAndRecord, mode: .default)
    try? session.setActive(true)
    let url = FileManager.default.temporaryDirectory
      .appendingPathComponent("strata-recording-\(UUID().uuidString).m4a")
    let settings: [String: Any] = [
      AVFormatIDKey: Int(kAudioFormatMPEG4AAC),
      AVSampleRateKey: 44_100.0,
      AVNumberOfChannelsKey: 1,
    ]
    recorder = try? AVAudioRecorder(url: url, settings: settings)
    recordingURL = url
    _ = recorder?.record()
    return NSNull()
  }

  @objc public func pauseRecordingAsync() -> Any {
    recorder?.pause()
    return NSNull()
  }

  @objc public func resumeRecordingAsync() -> Any {
    _ = recorder?.record()
    return NSNull()
  }

  @objc public func stopRecordingAsync() -> Any {
    recorder?.stop()
    try? AVAudioSession.sharedInstance().setActive(false)
    let url = recordingURL?.absoluteString ?? ""
    recorder = nil
    return url
  }

  @objc public func getStatusAsync() -> Any {
    [
      "isRecording": recorder?.isRecording ?? false,
      "url": recordingURL?.absoluteString ?? "",
      "status": recorder == nil ? "idle" : "recording",
    ] as [String: Any]
  }

  private static var permissionSnapshot: [String: Any] {
    let permission = AVAudioSession.sharedInstance().recordPermission
    let granted = permission == .granted
    let statusString: String
    switch permission {
    case .granted:
      statusString = "granted"
    case .denied:
      statusString = "denied"
    default:
      statusString = "undetermined"
    }
    return [
      "status": statusString,
      "granted": granted,
      "canAskAgain": permission == .undetermined,
    ]
  }
}
