// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the sqlite module (integration tranche,
/// replacing the legacy ObjC twin). No real sqlite3 is bundled in
/// this build; the legacy in-memory demo table (INSERT appends a
/// `lynxpo` row, CREATE clears, SELECT returns current rows) is
/// preserved 1:1. Registration name stays `SqliteModule` via
/// `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("SqliteModule") @interface SqliteModule
@objc(SqliteModule)
public final class SqliteModule: NSObject, SqliteModuleSpec {

  @objc public static var name: String { "SqliteModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "openDatabase": "openDatabase:",
      "execSync": "execSync:",
      "getAllSync": "getAllSync:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  private static var rows: [[String: Any]] = []

  @objc public func openDatabase(_ name: String) {
    // The demo table is held in memory; nothing to open.
    _ = name
  }

  @objc public func execSync(_ query: String) -> Any {
    let upper = query.uppercased()
    if upper.contains("INSERT") {
      Self.rows.append(["id": Self.rows.count + 1, "value": "lynxpo"])
    } else if upper.contains("CREATE") {
      Self.rows.removeAll()
    }
    // SELECT (and anything else) returns the current rows.
    return Self.rows
  }

  @objc public func getAllSync(_ query: String) -> Any {
    execSync(query)
  }
}
