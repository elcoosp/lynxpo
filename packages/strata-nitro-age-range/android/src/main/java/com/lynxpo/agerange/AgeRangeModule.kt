// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.agerange

import com.facebook.react.bridge.Arguments


/**
 * Kotlin shim for the age-range module (integration tranche, M8
 * module authored without a legacy twin). The Play Age Signals
 * API is not linked into this host build, so every query answers
 * honestly unavailable/null (the generated spec resolves
 * synchronously). Fake signals for tests are retained in memory
 * (mirroring the Rust core's test-support surface) but never
 * presented as real age data.
 */
class AgeRangeModule(private val context: android.content.Context)  {

  private var fakeAgeSignals: String? = null

  fun requestAgeRangeAsync(options: String): Any =
    Arguments.createMap().apply {
      putBoolean("available", false)
      putString(
        "error",
        "Age Signals are unavailable in this build (pending native integration).")
      putString("source", "AgeSignals")
    }

  fun requestAgeSignalsAccessAsync(): Any? = null

  fun isEligibleForAgeFeaturesAsync(): Any? = null

  fun getRequiredRegulatoryFeaturesAsync(): Any? = null

  fun showSignificantUpdateAcknowledgmentAsync(updateDescription: String): Any? = null

  fun setFakeAgeSignals(fake: String) {
    fakeAgeSignals = fake
  }
}
