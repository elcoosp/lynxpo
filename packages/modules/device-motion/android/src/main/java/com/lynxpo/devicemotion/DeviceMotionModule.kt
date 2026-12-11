// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.devicemotion

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorManager
import com.lynx.jsbridge.LynxMethod
import com.lynx.jsbridge.LynxNativeModule
import com.lynx.tasm.behavior.LynxContext
import com.lynx.jsbridge.Arguments
import com.lynx.react.bridge.WritableMap
import com.strata.devicemotion.generated.DeviceMotionModuleSpec

/**
 * Kotlin shim for the device-motion module (integration tranche,
 * M8 module authored without a legacy twin). Availability requires
 * both accelerometer and gyroscope sensors; motion readings need
 * no runtime permission, so permissions report granted.
 * Measurement events land with the native event bridge, so
 * listener registration is a no-op for now.
 */
@LynxNativeModule(name = "DeviceMotionModule")
class DeviceMotionModule(context: LynxContext) : DeviceMotionModuleSpec(context) {

  @LynxMethod
  override fun isAvailableAsync(): Any {
    val sm = mContext.getSystemService(Context.SENSOR_SERVICE) as? SensorManager ?: return false
    return sm.getDefaultSensor(Sensor.TYPE_ACCELEROMETER) != null &&
      sm.getDefaultSensor(Sensor.TYPE_GYROSCOPE) != null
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
