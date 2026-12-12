// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.splashscreen


/**
 * Kotlin twin for the splash-screen module (replaces the stray
 * legacy file that lived outside `src/main/java`, was unannotated,
 * and never compiled in any gate). The host has no native splash
 * screen to control — it is already hidden once the Lynx view
 * mounts — so the immediate resolutions mirror the iOS shim 1:1.
 */
class SplashScreenModule(private val context: android.content.Context)  {

  fun hideAsync(): Any = "hidden"

  fun preventAutoHideAsync(): Any? = null

  fun statusAsync(): Any = "hidden"
}
