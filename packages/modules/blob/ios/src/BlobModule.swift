// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the blob module (integration tranche, replacing
/// the legacy ObjC twin). Ported 1:1: an in-memory
/// blobId → (base64-decoded bytes, type) store with clamped
/// slicing and text/base64/arrayBuffer readbacks. Registration
/// name stays `BlobModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("BlobModule") @interface BlobModule
@objc(BlobModule)
public final class BlobModule: NSObject, BlobModuleSpec {

  @objc public static var name: String { "BlobModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "create": "create:type:",
      "size": "size:",
      "type": "type:",
      "slice": "slice:start:end:contentType:",
      "bytes": "bytes:",
      "text": "text:",
      "arrayBuffer": "arrayBuffer:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  private var store: [String: Data] = [:]
  private var types: [String: String] = [:]

  @objc public func create(_ payload: String, type: String) -> String? {
    let blobId = UUID().uuidString
    store[blobId] = Self.decode(payload)
    types[blobId] = type
    return blobId
  }

  @objc public func size(_ blobId: String) -> Double {
    Double(store[blobId]?.count ?? 0)
  }

  @objc public func type(_ blobId: String) -> String {
    types[blobId] ?? ""
  }

  @objc public func slice(
    _ blobId: String, start: Double, end: Double, contentType: String) -> String? {
    guard let data = store[blobId] else { return nil }
    let length = data.count
    var lower = Int(start)
    var upper = Int(end)
    if lower < 0 { lower = 0 }
    if upper > length || upper < 0 { upper = length }
    if lower > upper { lower = upper }
    let sliced = data.subdata(in: lower..<upper)
    let newId = UUID().uuidString
    store[newId] = sliced
    types[newId] = contentType
    return newId
  }

  @objc public func bytes(_ blobId: String) -> String? {
    store[blobId]?.base64EncodedString()
  }

  @objc public func text(_ blobId: String) -> String? {
    guard let data = store[blobId] else { return nil }
    return String(data: data, encoding: .utf8)
  }

  @objc public func arrayBuffer(_ blobId: String) -> String? {
    // ArrayBuffer of a blob is its raw bytes; base64 across the bridge.
    bytes(blobId)
  }

  private static func decode(_ payload: String) -> Data {
    // Payload is a base64 string (UTF-8 text is base64-encoded by the JS facade).
    if payload.isEmpty { return Data() }
    return Data(base64Encoded: payload, options: [.ignoreUnknownCharacters]) ?? Data()
  }
}
