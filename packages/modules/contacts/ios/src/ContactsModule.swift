// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Contacts
import Foundation

/// Swift shim for the contacts module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1 against
/// CNContactStore (status readback, fire-and-forget request,
/// contact/container counts). Registration name stays
/// `ContactsModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("ContactsModule") @interface ContactsModule
@objc(ContactsModule)
public final class ContactsModule: NSObject, ContactsModuleSpec {

  @objc public static var name: String { "ContactsModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "permissionsAsync": "permissionsAsync",
      "requestPermission": "requestPermission",
      "contactCount": "contactCount",
      "containerCount": "containerCount",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func permissionsAsync() -> Any {
    let status = CNContactStore.authorizationStatus(for: .contacts)
    let granted = status == .authorized
    let statusString: String
    switch status {
    case .authorized:
      statusString = "granted"
    case .denied, .restricted:
      statusString = "denied"
    default:
      statusString = "undetermined"
    }
    return ["status": statusString, "granted": granted] as [String: Any]
  }

  @objc public func requestPermission() {
    if CNContactStore.authorizationStatus(for: .contacts) == .authorized { return }
    let store = CNContactStore()
    store.requestAccess(for: .contacts) { _, _ in
      // The next permissionsAsync() call reflects the new status.
    }
  }

  @objc public func contactCount() -> Double {
    let store = CNContactStore()
    let identifierKey = CNContactIdentifierKey as CNKeyDescriptor
    let request = CNContactFetchRequest(keysToFetch: [identifierKey])
    var count = 0
    do {
      try store.enumerateContacts(with: request) { _, _ in
        count += 1
      }
    } catch {
      // Legacy twin ignored the error and returned the partial count.
    }
    return Double(count)
  }

  @objc public func containerCount() -> Double {
    let store = CNContactStore()
    let containers = try? store.containers(matching: nil)
    return Double(containers?.count ?? 0)
  }
}
