// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the age-range module (integration tranche, M8
/// module authored without a legacy twin). The Age Signals
/// framework is not linked into this host build, so every query
/// answers honestly unavailable/null (the generated spec resolves
/// synchronously). Fake signals for tests are retained in memory
/// (mirroring the Rust core's test-support surface) but never
/// presented as real age data. Registration name stays
/// `AgeRangeModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("AgeRangeModule") @interface AgeRangeModule
@objc(AgeRangeModule)
public final class AgeRangeModule: NSObject, AgeRangeModuleSpec {

  @objc public static var name: String { "AgeRangeModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "requestAgeRangeAsync": "requestAgeRangeAsync:",
      "requestAgeSignalsAccessAsync": "requestAgeSignalsAccessAsync",
      "isEligibleForAgeFeaturesAsync": "isEligibleForAgeFeaturesAsync",
      "getRequiredRegulatoryFeaturesAsync": "getRequiredRegulatoryFeaturesAsync",
      "showSignificantUpdateAcknowledgmentAsync": "showSignificantUpdateAcknowledgmentAsync:",
      "setFakeAgeSignals": "setFakeAgeSignals:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  private static var fakeAgeSignals: String?

  @objc public func requestAgeRangeAsync(_ options: String) -> Any {
    _ = options
    _ = Self.fakeAgeSignals
    return [
      "available": false,
      "error": "Age Signals are unavailable in this build (pending native integration).",
      "source": "AgeSignals",
    ] as [String: Any]
  }

  @objc public func requestAgeSignalsAccessAsync() -> Any {
    NSNull()
  }

  @objc public func isEligibleForAgeFeaturesAsync() -> Any {
    NSNull()
  }

  @objc public func getRequiredRegulatoryFeaturesAsync() -> Any {
    NSNull()
  }

  @objc public func showSignificantUpdateAcknowledgmentAsync(_ updateDescription: String) -> Any {
    _ = updateDescription
    return NSNull()
  }

  @objc public func setFakeAgeSignals(_ fake: String) {
    Self.fakeAgeSignals = fake
  }
}
