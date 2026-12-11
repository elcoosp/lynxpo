// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the music-library module (integration tranche,
/// replacing the legacy ObjC twin). Media-library access lands
/// with native integration; the legacy stub values (empty lists,
/// undetermined permissions) are preserved 1:1. Registration name
/// stays `MusicLibrary` via `@objc`.
@objc(MusicLibrary)
public final class MusicLibrary: NSObject, MusicLibrarySpec {
  @objc public func getAlbums() -> Any { [Any]() }

  @objc public func getSongs(_ albumId: String) -> Any {
    _ = albumId
    return [Any]()
  }

  @objc public func requestPermissions() -> Any { Self.undetermined }

  @objc public func getPermissions() -> Any { Self.undetermined }

  private static var undetermined: [String: Any] {
    ["status": "undetermined", "granted": false]
  }
}
