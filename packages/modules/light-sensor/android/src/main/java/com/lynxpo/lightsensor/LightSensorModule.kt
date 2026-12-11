// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.lightsensor

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorManager
import com.lynx.jsbridge.LynxMethod
import com.lynx.jsbridge.LynxNativeModule
import com.lynx.tasm.behavior.LynxContext
import com.lynx.jsbridge.Arguments
import com.lynx.react.bridge.WritableMap
import com.strata.lightsensor.generated.LightSensorModuleSpec

/**
 * Kotlin shim for the light-sensor module (integration tranche,
 * M8 module authored without a legacy twin). Unlike iOS, Android
 * exposes `TYPE_LIGHT` directly, so availability is the real
 * sensor check; readings need no runtime permission, so
 * permissions report granted.
 */
@LynxNativeModule(name = "LightSensorModule")
class LightSensorModule(context: LynxContext) : LightSensorModuleSpec(context) {

  @LynxMethod
  override fun isAvailableAsync(): Any {
    val sm = mContext.getSystemService(Context.SENSOR_SERVICE) as? SensorManager
    return sm?.getDefaultSensor(Sensor.TYPE_LIGHT) != null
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
