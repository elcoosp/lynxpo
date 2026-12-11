// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the font module (integration tranche, replacing
/// the legacy ObjC twin). Font loading registers names in the
/// module-scoped set, exactly as the legacy twin did; family
/// processing is the identity on non-web. Registration name stays
/// `FontModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("FontModule") @interface FontModule
@objc(FontModule)
public final class FontModule: NSObject, FontModuleSpec {

  @objc public static var name: String { "FontModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "isLoaded": "isLoaded:",
      "loadedFonts": "loadedFonts",
      "processFontFamily": "processFontFamily:",
      "loadAsync": "loadAsync:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  private static var loadedSet = Set<String>()

  @objc public func isLoaded(_ fontFamily: String) -> Bool {
    Self.loadedSet.contains(fontFamily)
  }

  @objc public func loadedFonts() -> Any {
    Array(Self.loadedSet)
  }

  @objc public func processFontFamily(_ fontFamily: String) -> String {
    // Faithful to expo-font: family name unchanged on non-web.
    fontFamily
  }

  @objc public func loadAsync(_ fontFamily: String) {
    Self.loadedSet.insert(fontFamily)
  }
}
