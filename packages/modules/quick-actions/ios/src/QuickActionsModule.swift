// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import UIKit

/// Swift shim for the quick-actions module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1 against
/// `UIApplication.shared.shortcutItems`; the initial action is
/// read from the host's shared-defaults bridge key. Registration
/// name stays `QuickActionsModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("QuickActionsModule") @interface QuickActionsModule
@objc(QuickActionsModule)
public final class QuickActionsModule: NSObject, QuickActionsModuleSpec {

  @objc public static var name: String { "QuickActionsModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getShortcutItemsAsync": "getShortcutItemsAsync",
      "setShortcutItemsAsync": "setShortcutItemsAsync:",
      "clearShortcutItemsAsync": "clearShortcutItemsAsync",
      "initialActionAsync": "initialActionAsync",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getShortcutItemsAsync() -> Any {
    (UIApplication.shared.shortcutItems ?? []).map { item -> [String: Any] in
      [
        "type": item.type,
        "title": item.localizedTitle,
        "subtitle": item.localizedSubtitle ?? "",
        "userInfo": item.userInfo ?? NSNull(),
      ]
    }
  }

  @objc public func setShortcutItemsAsync(_ items: Any) -> Any {
    let dicts = items as? [[String: Any]] ?? []
    UIApplication.shared.shortcutItems = dicts.map { dict in
      UIApplicationShortcutItem(
        type: dict["type"] as? String ?? "",
        localizedTitle: dict["title"] as? String ?? "",
        localizedSubtitle: dict["subtitle"] as? String,
        icon: nil,
        userInfo: nil
      )
    }
    return NSNull()
  }

  @objc public func clearShortcutItemsAsync() -> Any {
    UIApplication.shared.shortcutItems = nil
    return NSNull()
  }

  @objc public func initialActionAsync() -> Any {
    if let action = UserDefaults.standard.object(forKey: "lynxpo_qa_initial") as? [String: Any] {
      return action
    }
    return NSNull()
  }
}
