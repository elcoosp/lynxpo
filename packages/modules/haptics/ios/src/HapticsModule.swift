// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the haptics module (integration tranche,
/// replacing the pilot ObjC twin). Ported 1:1: string-keyed impact
/// styles, notification kinds, and selection feedback via UIKit
/// generators. Registration name stays `HapticsModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("HapticsModule") @interface HapticsModule
@objc(HapticsModule)
public final class HapticsModule: NSObject, HapticsModuleSpec {

  @objc public static var name: String { "HapticsModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "impact": "impact:",
      "notification": "notification:",
      "selection": "selection",
      "supportsHaptics": "supportsHaptics",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func impact(_ style: String) {
    let impactStyle: UIImpactFeedbackGenerator.FeedbackStyle
    // Rigid/soft styles need iOS 13+; fall back to the nearest
    // classic weight on older systems.
    if #available(iOS 13.0, *) {
      switch style {
      case "medium":
        impactStyle = .medium
      case "heavy":
        impactStyle = .heavy
      case "rigid":
        impactStyle = .rigid
      case "soft":
        impactStyle = .soft
      default:
        impactStyle = .light
      }
    } else {
      switch style {
      case "medium", "rigid":
        impactStyle = .medium
      case "heavy":
        impactStyle = .heavy
      default:
        impactStyle = .light
      }
    }
    UIImpactFeedbackGenerator(style: impactStyle).impactOccurred()
  }

  @objc public func notification(_ kind: String) {
    let type: UINotificationFeedbackGenerator.FeedbackType
    switch kind {
    case "warning":
      type = .warning
    case "error":
      type = .error
    default:
      type = .success
    }
    UINotificationFeedbackGenerator().notificationOccurred(type)
  }

  @objc public func selection() {
    UISelectionFeedbackGenerator().selectionChanged()
  }

  @objc public func supportsHaptics() -> Any {
    // Feedback generators exist since iOS 10; the deployment target
    // is iOS 12+, so haptics are always available where this loads.
    NSNumber(value: true)
  }
}
