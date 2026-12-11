// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the audio module (integration tranche, replacing
/// the legacy ObjC twin). No real audio engine runs in the
/// simulator showcase; the legacy stub status and no-op controls
/// are preserved 1:1 for API parity. Registration name stays
/// `Audio` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("Audio") @interface Audio
@objc(Audio)
public final class Audio: NSObject, AudioSpec {

  @objc public static var name: String { "Audio" }

  @objc public static var methodLookup: [String: String] {
    [
      "getStatus": "getStatus",
      "play": "play",
      "pause": "pause",
      "setVolume": "setVolume:",
      "setIsLooping": "setIsLooping:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getStatus() -> Any {
    [
      "isPlaying": false,
      "duration": 0.0,
      "position": 0.0,
      "isMuted": false,
      "volume": 1.0,
      "isLooping": false,
    ] as [String: Any]
  }

  @objc public func play() {}

  @objc public func pause() {}

  @objc public func setVolume(_ volume: Double) {
    _ = volume
  }

  @objc public func setIsLooping(_ looping: Bool) {
    _ = looping
  }
}
