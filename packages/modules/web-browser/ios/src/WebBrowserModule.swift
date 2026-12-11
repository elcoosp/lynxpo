// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the web-browser module (integration tranche,
/// replacing the legacy ObjC twin). The legacy values (available,
/// empty initial URL) are preserved 1:1 until SFSafariViewController
/// presentation lands with native integration. Registration name
/// stays `WebBrowserModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("WebBrowserModule") @interface WebBrowserModule
@objc(WebBrowserModule)
public final class WebBrowserModule: NSObject, WebBrowserModuleSpec {

  @objc public static var name: String { "WebBrowserModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isAvailable": "isAvailable",
      "initialURL": "initialURL",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func isAvailable() -> Bool { true }

  @objc public func initialURL() -> String { "" }
}
