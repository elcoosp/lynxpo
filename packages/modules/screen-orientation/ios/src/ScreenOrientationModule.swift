// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the screen-orientation module (integration
/// tranche, replacing the legacy ObjC twin). Orientation reads the
/// window scene first (as legacy), lock requests a geometry update
/// on iOS 16+ falling back to the legacy KVC path, and the lock
/// state reports Sensor (4) since iOS has no global lock.
/// Registration name stays `ScreenOrientationModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("ScreenOrientationModule") @interface ScreenOrientationModule
@objc(ScreenOrientationModule)
public final class ScreenOrientationModule: NSObject, ScreenOrientationModuleSpec {

  @objc public static var name: String { "ScreenOrientationModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getOrientation": "getOrientation",
      "getOrientationLock": "getOrientationLock",
      "supportsOrientationLock": "supportsOrientationLock",
      "getOrientationAsync": "getOrientationAsync",
      "getOrientationLockAsync": "getOrientationLockAsync",
      "lockAsync": "lockAsync:",
      "unlockAsync": "unlockAsync",
      "lockPlatformAsync": "lockPlatformAsync:",
      "supportsOrientationLockAsync": "supportsOrientationLockAsync",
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
  @objc public func getOrientation() -> Double {
    if #available(iOS 13.0, *),
       let scene = UIApplication.shared.connectedScenes
         .compactMap({ $0 as? UIWindowScene }).first {
      switch scene.interfaceOrientation {
      case .portrait:
        return 1
      case .portraitUpsideDown:
        return 2
      case .landscapeLeft:
        return 3
      case .landscapeRight:
        return 4
      default:
        break
      }
    }
    switch UIDevice.current.orientation {
    case .portrait:
      return 1
    case .portraitUpsideDown:
      return 2
    case .landscapeLeft:
      return 3
    case .landscapeRight:
      return 4
    default:
      return 1 // upright/portrait is the default posture
    }
  }

  @objc public func getOrientationLock() -> Double {
    // Index 4 is "Sensor" (unlocked) in the showcase UI; iOS does
    // not enforce a global orientation lock.
    4
  }

  @objc public func supportsOrientationLock() -> Bool { false }

  @objc public func getOrientationAsync() -> Any {
    NSNumber(value: getOrientation())
  }

  @objc public func getOrientationLockAsync() -> Any {
    NSNumber(value: getOrientationLock())
  }

  @objc public func lockAsync(_ orientation: Double) -> Any {
    Self.lock(orientation: Int(orientation))
    return NSNull()
  }

  @objc public func unlockAsync() -> Any {
    Self.lock(orientation: 0)
    return NSNull()
  }

  @objc public func lockPlatformAsync(_ orientation: Double) -> Any {
    _ = orientation // Platform lock not directly mappable on iOS; no-op.
    return NSNull()
  }

  @objc public func supportsOrientationLockAsync() -> Any {
    NSNumber(value: supportsOrientationLock())
  }

  @objc public func addListener(_ eventName: String) {
    // The showcase reads values via the *Async APIs, not native
    // events, so listener registration is a safe no-op here.
    _ = eventName
  }

  @objc public func removeListeners(_ count: Double) {
    _ = count
  }

  private static func lock(orientation: Int) {
    let target: UIInterfaceOrientation
    switch orientation {
    case 3:
      target = .landscapeLeft
    case 4:
      target = .landscapeRight
    case 2:
      target = .portraitUpsideDown
    default:
      target = .portrait
    }
    if #available(iOS 16.0, *) {
      guard let scene = UIApplication.shared.connectedScenes
              .compactMap({ $0 as? UIWindowScene }).first else { return }
      let mask: UIInterfaceOrientationMask = switch target {
      case .landscapeLeft:
        .landscapeLeft
      case .landscapeRight:
        .landscapeRight
      case .portraitUpsideDown:
        .portraitUpsideDown
      default:
        .portrait
      }
      scene.requestGeometryUpdate(
        UIWindowScene.GeometryPreferences.iOS(interfaceOrientations: mask)) { _ in }
    } else {
      UIDevice.current.setValue(target.rawValue, forKey: "orientation")
    }
  }
}
