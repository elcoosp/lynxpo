// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.hinge

import com.lynx.jsbridge.LynxMethod
import com.lynx.jsbridge.LynxNativeModule
import com.lynx.tasm.behavior.LynxContext
import com.strata.hinge.generated.HingeModuleSpec

/**
 * Kotlin shim for the hinge module (integration tranche, M8
 * module authored without a legacy twin). Foldable posture APIs
 * (Jetpack WindowManager) are not linked into this host build, so
 * availability is honestly false and there is never a current
 * hinge record.
 */
@LynxNativeModule(name = "HingeModule")
class HingeModule(context: LynxContext) : HingeModuleSpec(context) {

  @LynxMethod
  override fun isAvailable(): Boolean = false

  @LynxMethod
  override fun getHinge(): Any? = null

  @LynxMethod
  override fun addListener(eventName: String) {}

  @LynxMethod
  override fun removeListeners(count: Double) {}
}
