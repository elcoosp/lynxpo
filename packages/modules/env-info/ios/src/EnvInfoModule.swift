// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the env-info module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1, including the
/// compile-time simulator detection (`targetEnvironment` is the
/// Swift form of `TARGET_OS_SIMULATOR`) and the executable-mtime
/// install-time heuristic. Registration name stays `EnvInfoModule`
/// via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("EnvInfoModule") @interface EnvInfoModule
@objc(EnvInfoModule)
public final class EnvInfoModule: NSObject, EnvInfoModuleSpec {

  @objc public static var name: String { "EnvInfoModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isRunningOnDevice": "isRunningOnDevice",
      "installTime": "installTime",
      "envInfo": "envInfo",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isRunningOnDevice() -> Bool {
    #if targetEnvironment(simulator)
      false
    #else
      true
    #endif
  }

  @objc public func installTime() -> Double {
    guard let execPath = Bundle.main.executablePath else { return 0 }
    let attrs = try? FileManager.default.attributesOfItem(atPath: execPath)
    if let date = attrs?[.modificationDate] as? Date {
      return date.timeIntervalSince1970 * 1000
    }
    return 0
  }

  @objc public func envInfo() -> Any {
    let info = Bundle.main.infoDictionary
    return [
      "isRunningOnDevice": isRunningOnDevice(),
      "installTime": installTime(),
      "osName": "iOS",
      "osVersion": UIDevice.current.systemVersion,
      "appVersion": info?["CFBundleVersion"] ?? NSNull(),
      "appId": info?["CFBundleIdentifier"] ?? NSNull(),
    ] as [String: Any]
  }
}
