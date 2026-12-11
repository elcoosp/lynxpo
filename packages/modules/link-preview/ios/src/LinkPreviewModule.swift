// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the link-preview module (integration tranche,
/// replacing the legacy ObjC twin). Returns the legacy best-effort
/// synchronous summary (full LPMetadataProvider fetch is async and
/// lands with native integration). Registration name stays
/// `LinkPreviewModule` via `@objc`.
@objc(LinkPreviewModule)
public final class LinkPreviewModule: NSObject, LinkPreviewModuleSpec {
  @objc public func generateLinkPreviewAsync(_ url: String) -> Any {
    if #available(iOS 13.0, *) {
      return [
        "url": url,
        "title": url,
        "description": NSNull(),
        "images": [String](),
      ] as [String: Any]
    }
    return ["url": url] as [String: Any]
  }
}
