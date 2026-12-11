// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the haptics module (integration tranche,
/// replacing the pilot ObjC twin). Ported 1:1: string-keyed impact
/// styles, notification kinds, and selection feedback via UIKit
/// generators. Registration name stays `HapticsModule` via `@objc`.
@objc(HapticsModule)
public final class HapticsModule: NSObject, HapticsModuleSpec {
  @objc public func impact(_ style: String) {
    let impactStyle: UIImpactFeedbackStyle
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
    UIImpactFeedbackGenerator(style: impactStyle).impactOccurred()
  }

  @objc public func notification(_ kind: String) {
    let type: UINotificationFeedbackType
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
