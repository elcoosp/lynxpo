// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the video module (integration tranche, replacing
/// the legacy ObjC twin). AVPlayer-backed playback lands with
/// native integration; the legacy stub status and no-op controls
/// are preserved 1:1. Registration name stays `Video` via `@objc`.
@objc(Video)
public final class Video: NSObject, VideoSpec {
  @objc public func getStatus() -> Any {
    [
      "isPlaying": false,
      "position": 0.0,
      "duration": 0.0,
      "isMuted": false,
      "volume": 1.0,
    ] as [String: Any]
  }

  @objc public func play() {}

  @objc public func pause() {}

  @objc public func setVolume(_ volume: Double) {
    _ = volume
  }

  @objc public func setMuted(_ muted: Bool) {
    _ = muted
  }
}
