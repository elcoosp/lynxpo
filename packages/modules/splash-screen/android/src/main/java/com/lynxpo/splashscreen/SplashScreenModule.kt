// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.splashscreen

import com.lynx.jsbridge.LynxMethod
import com.lynx.jsbridge.LynxNativeModule
import com.lynx.tasm.behavior.LynxContext
import com.strata.splashscreen.generated.SplashScreenModuleSpec

/**
 * Kotlin twin for the splash-screen module (replaces the stray
 * legacy file that lived outside `src/main/java`, was unannotated,
 * and never compiled in any gate). The host has no native splash
 * screen to control — it is already hidden once the Lynx view
 * mounts — so the immediate resolutions mirror the iOS shim 1:1.
 */
@LynxNativeModule(name = "SplashScreenModule")
class SplashScreenModule(context: LynxContext) : SplashScreenModuleSpec(context) {

  @LynxMethod
  override fun hideAsync(): Any = "hidden"

  @LynxMethod
  override fun preventAutoHideAsync(): Any? = null

  @LynxMethod
  override fun statusAsync(): Any = "hidden"
}
