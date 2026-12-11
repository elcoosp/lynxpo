// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the file-system module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1 against the
/// Documents sandbox: traversal-rejecting path resolution, string
/// write/read, info, directory creation, and deletion. All async
/// spec methods return synchronously with the legacy values
/// (`nil` results become `NSNull` across the bridge). Registration
/// name stays `FileSystemModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("FileSystemModule") @interface FileSystemModule
@objc(FileSystemModule)
public final class FileSystemModule: NSObject, FileSystemModuleSpec {

  @objc public static var name: String { "FileSystemModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "writeAsStringAsync": "writeAsStringAsync:contents:",
      "readAsStringAsync": "readAsStringAsync:",
      "getInfoAsync": "getInfoAsync:",
      "makeDirectoryAsync": "makeDirectoryAsync:",
      "deleteAsync": "deleteAsync:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc(writeAsStringAsync:contents:)
  public func write(asStringAsync path: String, contents: String) -> Any {
    guard let full = Self.resolvePath(path) else { return NSNull() }
    let parent = (full as NSString).deletingLastPathComponent
    try? FileManager.default.createDirectory(
      atPath: parent, withIntermediateDirectories: true)
    _ = try? Data(contents.utf8).write(
      to: URL(fileURLWithPath: full), options: [.atomic])
    return NSNull()
  }

  @objc(readAsStringAsync:)
  public func read(asStringAsync path: String) -> Any {
    guard let full = Self.resolvePath(path),
          FileManager.default.fileExists(atPath: full),
          let data = try? Data(contentsOf: URL(fileURLWithPath: full))
    else { return NSNull() }
    return String(decoding: data, as: UTF8.self)
  }

  @objc public func getInfoAsync(_ path: String) -> Any {
    guard let full = Self.resolvePath(path) else { return NSNull() }
    var isDirectory: ObjCBool = false
    let exists = FileManager.default.fileExists(atPath: full, isDirectory: &isDirectory)
    let attrs = exists ? try? FileManager.default.attributesOfItem(atPath: full) : nil
    let size = (attrs?[.size] as? NSNumber)?.int64Value ?? 0
    return [
      "exists": exists,
      "isDirectory": isDirectory.boolValue,
      "size": size,
      "uri": URL(fileURLWithPath: full).absoluteString,
    ] as [String: Any]
  }

  @objc public func makeDirectoryAsync(_ path: String) -> Any {
    guard let full = Self.resolvePath(path) else { return NSNull() }
    let ok = (try? FileManager.default.createDirectory(
      atPath: full, withIntermediateDirectories: true)) != nil
    return NSNumber(value: ok || FileManager.default.fileExists(atPath: full))
  }

  @objc public func deleteAsync(_ path: String) -> Any {
    guard let full = Self.resolvePath(path),
          FileManager.default.fileExists(atPath: full) else {
      return NSNull()
    }
    let ok = (try? FileManager.default.removeItem(atPath: full)) != nil
    return NSNumber(value: ok)
  }

  private static var documentsDir: String {
    FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)
      .first?.path ?? ""
  }

  private static func resolvePath(_ path: String) -> String? {
    if path.isEmpty { return nil }
    let clean = path.hasPrefix("/") ? String(path.dropFirst()) : path
    // Reject path traversal outside the sandbox.
    if clean.contains("..") { return nil }
    return (documentsDir as NSString).appendingPathComponent(clean)
  }
}
