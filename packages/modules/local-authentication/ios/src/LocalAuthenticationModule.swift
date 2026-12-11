// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import LocalAuthentication

/// Swift shim for the local-authentication module (integration
/// tranche, replacing the legacy ObjC twin). Ported 1:1 against
/// LAContext: biometric policy evaluability drives hardware/
/// enrolled/level answers, and `authenticateAsync` still starts
/// evaluation but returns the pending-integration record because
/// the reply cannot resolve the synchronous spec. Registration
/// name stays `LocalAuthenticationModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("LocalAuthenticationModule") @interface LocalAuthenticationModule
@objc(LocalAuthenticationModule)
public final class LocalAuthenticationModule: NSObject, LocalAuthenticationModuleSpec {

  @objc public static var name: String { "LocalAuthenticationModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "hasHardware": "hasHardware",
      "isEnrolled": "isEnrolled",
      "getEnrolledLevel": "getEnrolledLevel",
      "supportedAuthenticationTypes": "supportedAuthenticationTypes",
      "hasHardwareAsync": "hasHardwareAsync",
      "isEnrolledAsync": "isEnrolledAsync",
      "getEnrolledLevelAsync": "getEnrolledLevelAsync",
      "supportedAuthenticationTypesAsync": "supportedAuthenticationTypesAsync",
      "authenticateAsync": "authenticateAsync:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func hasHardware() -> Bool {
    var error: NSError?
    let evaluable = LAContext().canEvaluatePolicy(
      .deviceOwnerAuthenticationWithBiometrics, error: &error)
    if evaluable { return true }
    guard let error else { return false }
    return error.code != LAError.biometryNotAvailable.rawValue
      && error.code != LAError.biometryNotEnrolled.rawValue
      && error.code != LAError.passcodeNotSet.rawValue
  }

  @objc public func isEnrolled() -> Bool {
    var error: NSError?
    return LAContext().canEvaluatePolicy(
      .deviceOwnerAuthenticationWithBiometrics, error: &error)
  }

  @objc public func getEnrolledLevel() -> String? {
    var error: NSError?
    let evaluable = LAContext().canEvaluatePolicy(
      .deviceOwnerAuthenticationWithBiometrics, error: &error)
    return evaluable ? "STRONG" : "NONE"
  }

  @objc public func supportedAuthenticationTypes() -> String? {
    let context = LAContext()
    switch context.biometryType {
    case .touchID:
      return "FINGERPRINT"
    case .faceID:
      return "FACE"
    default:
      return ""
    }
  }

  @objc public func hasHardwareAsync() -> Any {
    NSNumber(value: hasHardware())
  }

  @objc public func isEnrolledAsync() -> Any {
    NSNumber(value: isEnrolled())
  }

  @objc public func getEnrolledLevelAsync() -> Any {
    getEnrolledLevel() ?? NSNull()
  }

  @objc public func supportedAuthenticationTypesAsync() -> Any {
    supportedAuthenticationTypes() ?? NSNull()
  }

  @objc public func authenticateAsync(_ prompt: String) -> Any {
    let context = LAContext()
    let reason = prompt.isEmpty ? "Authenticate" : prompt
    context.evaluatePolicy(
      .deviceOwnerAuthenticationWithBiometrics, localizedReason: reason) { _, _ in
        // Async reply cannot return synchronously (pending integration).
      }
    return [
      "success": false,
      "error": "Interactive authentication result delivery is asynchronous (pending native integration).",
      "warning": "",
    ] as [String: Any]
  }
}
