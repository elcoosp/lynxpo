// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the application module (integration tranche,
/// replacing the legacy ObjC twin). Info-plist values and the
/// Documents-creation install time are ported 1:1. The generated
/// spec's `androidId`/`getLastUpdateTime` have no direct iOS
/// counterpart (the legacy twin did not register them); `androidId`
/// answers empty and last-update mirrors the install time, which
/// is how iOS reports a (re)installed bundle's timestamps.
/// Registration name stays `ApplicationModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("ApplicationModule") @interface ApplicationModule
@objc(ApplicationModule)
public final class ApplicationModule: NSObject, ApplicationModuleSpec {

  @objc public static var name: String { "ApplicationModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "applicationName": "applicationName",
      "applicationId": "applicationId",
      "nativeApplicationVersion": "nativeApplicationVersion",
      "nativeBuildVersion": "nativeBuildVersion",
      "androidId": "androidId",
      "getInstallationTime": "getInstallationTime",
      "getLastUpdateTime": "getLastUpdateTime",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  private static var infoPlist: [String: Any] {
    Bundle.main.infoDictionary ?? [:]
  }

  @objc public func applicationName() -> String {
    Self.infoPlist["CFBundleDisplayName"] as? String ?? ""
  }

  @objc public func applicationId() -> String {
    Self.infoPlist["CFBundleIdentifier"] as? String ?? ""
  }

  @objc public func nativeApplicationVersion() -> String {
    Self.infoPlist["CFBundleShortVersionString"] as? String ?? ""
  }

  @objc public func nativeBuildVersion() -> String {
    Self.infoPlist["CFBundleVersion"] as? String ?? ""
  }

  @objc public func androidId() -> String {
    // No Android ID exists on iOS.
    ""
  }

  @objc public func getInstallationTime() -> Double {
    // Mirror Expo: NSFileCreationDate of the Documents directory.
    guard let docs = FileManager.default.urls(
      for: .documentDirectory, in: .userDomainMask).last else {
      return 0
    }
    let attrs = try? FileManager.default.attributesOfItem(atPath: docs.path)
    guard let date = attrs?[.creationDate] as? Date else { return 0 }
    return date.timeIntervalSince1970 * 1000
  }

  @objc public func getLastUpdateTime() -> Double {
    getInstallationTime()
  }
}
