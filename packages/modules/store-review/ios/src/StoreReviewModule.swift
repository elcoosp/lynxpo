// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import StoreKit
import UIKit

/// Swift shim for the store-review module (integration tranche,
/// replacing the legacy ObjC twin). Presentation of the system
/// review prompt is left to StoreKit's own throttling, exactly as
/// the legacy twin did. Registration name stays
/// `StoreReviewModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("StoreReviewModule") @interface StoreReviewModule
@objc(StoreReviewModule)
public final class StoreReviewModule: NSObject, StoreReviewModuleSpec {

  @objc public static var name: String { "StoreReviewModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailable": "isAvailable",
      "isAvailableAsync": "isAvailableAsync",
      "requestReviewAsync": "requestReviewAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailable() -> Bool {
    // SKStoreReviewController exists since iOS 10.3, below the
    // iOS 12+ deployment target, so it is always present here.
    true
  }

  @objc public func isAvailableAsync() -> Any {
    NSNumber(value: isAvailable())
  }

  @objc public func requestReviewAsync() -> Any {
    // Deployment target is iOS 12+; the scene-based API needs
    // iOS 14+, guarded so older systems simply skip the prompt
    // (the legacy twin's pre-scene call is deprecated upstream).
    if #available(iOS 14.0, *),
       let scene = UIApplication.shared.connectedScenes
         .compactMap({ $0 as? UIWindowScene })
         .first(where: { $0.activationState == .foregroundActive }) {
      SKStoreReviewController.requestReview(in: scene)
    }
    // Legacy twin returned nil after requesting.
    return NSNull()
  }
}
