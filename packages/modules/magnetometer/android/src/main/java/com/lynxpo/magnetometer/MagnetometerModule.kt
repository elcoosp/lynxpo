// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.magnetometer

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorManager
import com.lynx.jsbridge.LynxMethod
import com.lynx.jsbridge.LynxNativeModule
import com.lynx.tasm.behavior.LynxContext
import com.lynx.jsbridge.Arguments
import com.lynx.react.bridge.WritableMap
import com.strata.magnetometer.generated.MagnetometerModuleSpec

/**
 * Kotlin shim for the magnetometer module (integration tranche,
 * M8 module authored without a legacy twin). Availability is the
 * real `TYPE_MAGNETIC_FIELD` sensor check; readings need no
 * runtime permission, so permissions report granted. Measurement
 * events land with the native event bridge, so listener
 * registration is a no-op for now.
 */
@LynxNativeModule(name = "MagnetometerModule")
class MagnetometerModule(context: LynxContext) : MagnetometerModuleSpec(context) {

  @LynxMethod
  override fun isAvailableAsync(): Any {
    val sm = mContext.getSystemService(Context.SENSOR_SERVICE) as? SensorManager
    return sm?.getDefaultSensor(Sensor.TYPE_MAGNETIC_FIELD) != null
  }

  @LynxMethod
  override fun getPermissionsAsync(): Any = grantedMap()

  @LynxMethod
  override fun requestPermissionsAsync(): Any = grantedMap()

  @LynxMethod
  override fun addListener(eventName: String) {}

  @LynxMethod
  override fun removeListeners(count: Double) {}

  private fun grantedMap() =
    Arguments.createMap().apply {
      putString("status", "granted")
      putBoolean("granted", true)
      putBoolean("canAskAgain", false)
    }
}
