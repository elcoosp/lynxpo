// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.agerange

import com.lynx.jsbridge.LynxMethod
import com.lynx.jsbridge.LynxNativeModule
import com.lynx.tasm.behavior.LynxContext
import com.lynx.jsbridge.Arguments
import com.lynx.react.bridge.WritableMap
import com.strata.agerange.generated.AgeRangeModuleSpec

/**
 * Kotlin shim for the age-range module (integration tranche, M8
 * module authored without a legacy twin). The Play Age Signals
 * API is not linked into this host build, so every query answers
 * honestly unavailable/null (the generated spec resolves
 * synchronously). Fake signals for tests are retained in memory
 * (mirroring the Rust core's test-support surface) but never
 * presented as real age data.
 */
@LynxNativeModule(name = "AgeRangeModule")
class AgeRangeModule(context: LynxContext) : AgeRangeModuleSpec(context) {

  private var fakeAgeSignals: String? = null

  @LynxMethod
  override fun requestAgeRangeAsync(options: String): Any =
    Arguments.createMap().apply {
      putBoolean("available", false)
      putString(
        "error",
        "Age Signals are unavailable in this build (pending native integration).")
      putString("source", "AgeSignals")
    }

  @LynxMethod
  override fun requestAgeSignalsAccessAsync(): Any? = null

  @LynxMethod
  override fun isEligibleForAgeFeaturesAsync(): Any? = null

  @LynxMethod
  override fun getRequiredRegulatoryFeaturesAsync(): Any? = null

  @LynxMethod
  override fun showSignificantUpdateAcknowledgmentAsync(updateDescription: String): Any? = null

  @LynxMethod
  override fun setFakeAgeSignals(fake: String) {
    fakeAgeSignals = fake
  }
}
