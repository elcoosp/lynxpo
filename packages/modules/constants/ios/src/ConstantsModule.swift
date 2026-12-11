// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the constants module (integration tranche,
/// replacing the legacy ObjC twin). Registration name stays
/// `ConstantsModule` via `@objc`; methods mirror the generated
/// `ConstantsModuleSpec` protocol ported 1:1 from the ObjC twin.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("ConstantsModule") @interface ConstantsModule
@objc(ConstantsModule)
public final class ConstantsModule: NSObject, ConstantsModuleSpec {

  @objc public static var name: String { "ConstantsModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "appOwnership": "appOwnership",
      "platform": "platform",
      "executionEnvironment": "executionEnvironment",
      "sessionId": "sessionId",
      "installationId": "installationId",
      "isHeadless": "isHeadless",
      "systemFonts": "systemFonts",
      "version": "version",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func appOwnership() -> String {
    // Lynxpo runs as a bare app, mirroring Expo's bare workflow.
    "bare"
  }

  @objc public func platform() -> String { "ios" }

  @objc public func executionEnvironment() -> String { "bare" }

  @objc public func sessionId() -> String {
    UUID().uuidString
  }

  @objc public func installationId() -> String {
    UIDevice.current.identifierForVendor?.uuidString ?? ""
  }

  @objc public func isHeadless() -> Bool { false }

  @objc public func systemFonts() -> Any {
    UIFont.familyNames
  }

  @objc public func version() -> Any {
    let info = Bundle.main.infoDictionary
    let build = info?["CFBundleVersion"] as? String ?? ""
    return ["nativeBuildVersion": build, "sdkVersion": NSNull()] as [String: Any]
  }
}
