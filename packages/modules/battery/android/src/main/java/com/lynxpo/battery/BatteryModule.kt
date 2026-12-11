// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules

import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.BatteryManager
import android.os.PowerManager
import com.lynx.jsbridge.LynxMethod
import com.lynx.jsbridge.LynxNativeModule
import com.lynx.tasm.behavior.LynxContext
import com.strata.battery.generated.BatteryModuleSpec

/**
 * Kotlin shim for the battery module (integration tranche pilot,
 * replacing the legacy Java twin). Exposes battery info to JS via
 * `NativeModules.BatteryModule`, implementing the generated
 * `BatteryModuleSpec` from `spec/battery.spec.ts`. The
 * event/listener surface of expo-battery is intentionally omitted —
 * it requires an async event bridge beyond this module's contract.
 */
@LynxNativeModule(name = "BatteryModule")
class BatteryModule(context: LynxContext) : BatteryModuleSpec(context) {

  @LynxMethod
  override fun getBatteryLevel(): Double {
    val batteryIntent =
        mContext.registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
            ?: return -1.0
    val level = batteryIntent.getIntExtra(BatteryManager.EXTRA_LEVEL, -1)
    val scale = batteryIntent.getIntExtra(BatteryManager.EXTRA_SCALE, -1)
    if (level < 0 || scale <= 0) {
      return -1.0
    }
    return level.toDouble() / scale.toDouble()
  }

  @LynxMethod
  override fun getBatteryState(): Double {
    val batteryIntent =
        mContext.registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
            ?: return 0.0 // UNKNOWN
    val status = batteryIntent.getIntExtra(BatteryManager.EXTRA_STATUS, -1)
    val plugged = batteryIntent.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0)
    return when (status) {
      BatteryManager.BATTERY_STATUS_FULL -> 3.0 // FULL
      BatteryManager.BATTERY_STATUS_CHARGING -> 2.0 // CHARGING
      BatteryManager.BATTERY_STATUS_NOT_CHARGING -> if (plugged != 0) 4.0 else 1.0
      BatteryManager.BATTERY_STATUS_DISCHARGING -> 1.0 // UNPLUGGED
      else -> 0.0 // UNKNOWN
    }
  }

  @LynxMethod
  override fun isLowPowerModeEnabled(): Boolean {
    val pm = mContext.getSystemService(Context.POWER_SERVICE) as? PowerManager
    return pm?.isPowerSaveMode ?: false
  }

  @LynxMethod
  override fun isBatteryOptimizationEnabled(): Boolean {
    val pm = mContext.getSystemService(Context.POWER_SERVICE) as? PowerManager ?: return false
    return !pm.isIgnoringBatteryOptimizations(mContext.packageName)
  }
}
