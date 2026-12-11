// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the brightness module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1 against
/// `UIScreen.main.brightness`; iOS always reports system brightness
/// (manual mode 2) since auto-brightness is not directly readable.
/// Registration name stays `BrightnessModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("BrightnessModule") @interface BrightnessModule
@objc(BrightnessModule)
public final class BrightnessModule: NSObject, BrightnessModuleSpec {

  @objc public static var name: String { "BrightnessModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getBrightness": "getBrightness",
      "getSystemBrightness": "getSystemBrightness",
      "isUsingSystemBrightness": "isUsingSystemBrightness",
      "getSystemBrightnessMode": "getSystemBrightnessMode",
      "getBrightnessAsync": "getBrightnessAsync",
      "setBrightnessAsync": "setBrightnessAsync:",
      "getSystemBrightnessAsync": "getSystemBrightnessAsync",
      "isUsingSystemBrightnessAsync": "isUsingSystemBrightnessAsync",
      "getSystemBrightnessModeAsync": "getSystemBrightnessModeAsync",
      "addListener": "addListener:",
      "removeListeners": "removeListeners:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getBrightness() -> Double {
    Double(UIScreen.main.brightness)
  }

  @objc public func getSystemBrightness() -> Double {
    Double(UIScreen.main.brightness)
  }

  @objc public func isUsingSystemBrightness() -> Bool { true }

  @objc public func getSystemBrightnessMode() -> Double {
    // MANUAL on iOS (system auto-brightness not directly readable).
    2
  }

  @objc public func getBrightnessAsync() -> Any {
    NSNumber(value: getBrightness())
  }

  @objc public func setBrightnessAsync(_ value: Double) -> Any {
    UIScreen.main.brightness = CGFloat(value)
    return NSNull()
  }

  @objc public func getSystemBrightnessAsync() -> Any {
    NSNumber(value: getSystemBrightness())
  }

  @objc public func isUsingSystemBrightnessAsync() -> Any {
    NSNumber(value: isUsingSystemBrightness())
  }

  @objc public func getSystemBrightnessModeAsync() -> Any {
    NSNumber(value: getSystemBrightnessMode())
  }

  @objc public func addListener(_ eventName: String) {
    // The showcase reads values via the *Async APIs, not native
    // events, so listener registration is a safe no-op here.
    _ = eventName
  }

  @objc public func removeListeners(_ count: Double) {
    _ = count
  }
}
