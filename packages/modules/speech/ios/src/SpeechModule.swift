// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import AVFoundation
import Foundation

/// Swift shim for the speech module (integration tranche,
/// replacing the legacy ObjC twin). No module-scoped synthesizer
/// instance is retained, so nothing is ever speaking (mirrors the
/// legacy/Android behavior); the voice list is read live from
/// AVSpeechSynthesisVoice. Registration name stays `SpeechModule`
/// via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("SpeechModule") @interface SpeechModule
@objc(SpeechModule)
public final class SpeechModule: NSObject, SpeechModuleSpec {

  @objc public static var name: String { "SpeechModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isSpeaking": "isSpeaking",
      "supported": "supported",
      "voices": "voices",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isSpeaking() -> Bool { false }

  @objc public func supported() -> Bool { true }

  @objc public func voices() -> Any {
    AVSpeechSynthesisVoice.speechVoices().map { voice in
      [
        "name": voice.name,
        "identifier": voice.identifier,
        "language": voice.language,
      ] as [String: Any]
    }
  }
}
