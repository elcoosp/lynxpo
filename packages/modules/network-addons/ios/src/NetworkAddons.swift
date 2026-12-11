// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the network-addons module (integration tranche,
/// replacing the legacy ObjC twin). The certificate-info surface
/// keeps the legacy synchronous placeholder (live trust chain is
/// not surfaced in this showcase); interceptor registration is the
/// legacy non-empty-name check. Registration name stays
/// `NetworkAddons` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("NetworkAddons") @interface NetworkAddons
@objc(NetworkAddons)
public final class NetworkAddons: NSObject, NetworkAddonsSpec {

  @objc public static var name: String { "NetworkAddons" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailableAsync": "isAvailableAsync",
      "certificateInfoAsync": "certificateInfoAsync:",
      "addInterceptorAsync": "addInterceptorAsync:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailableAsync() -> Bool { true }

  @objc public func certificateInfoAsync(_ host: String) -> Any {
    if host.isEmpty {
      return ["available": false, "error": "missing host"] as [String: Any]
    }
    let target = host.hasPrefix("http") ? host : "https://" + host
    guard URL(string: target) != nil else {
      return ["available": false, "error": "invalid url"] as [String: Any]
    }
    return [
      "available": true,
      "host": host,
      "source": "NSURLSession",
    ] as [String: Any]
  }

  @objc public func addInterceptorAsync(_ name: String) -> Bool {
    !name.isEmpty
  }
}
