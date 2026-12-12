// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.hinge


/**
 * Kotlin shim for the hinge module (integration tranche, M8
 * module authored without a legacy twin). Foldable posture APIs
 * (Jetpack WindowManager) are not linked into this host build, so
 * availability is honestly false and there is never a current
 * hinge record.
 */
class HingeModule(private val context: android.content.Context)  {

  fun isAvailable(): Boolean = false

  fun getHinge(): Any? = null

  fun addListener(eventName: String) {}

  fun removeListeners(count: Double) {}
}
