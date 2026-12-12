// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.lightsensor

import com.facebook.react.bridge.Arguments

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorManager

/**
 * Kotlin shim for the light-sensor module (integration tranche,
 * M8 module authored without a legacy twin). Unlike iOS, Android
 * exposes `TYPE_LIGHT` directly, so availability is the real
 * sensor check; readings need no runtime permission, so
 * permissions report granted.
 */
class LightSensorModule(private val context: android.content.Context)  {
  private val mContext: android.content.Context
    get() = context

  fun isAvailableAsync(): Any {
    val sm = mContext.getSystemService(Context.SENSOR_SERVICE) as? SensorManager
    return sm?.getDefaultSensor(Sensor.TYPE_LIGHT) != null
  }

  fun getPermissionsAsync(): Any = grantedMap()

  fun requestPermissionsAsync(): Any = grantedMap()

  fun addListener(eventName: String) {}

  fun removeListeners(count: Double) {}

  private fun grantedMap() =
    Arguments.createMap().apply {
      putString("status", "granted")
      putBoolean("granted", true)
      putBoolean("canAskAgain", false)
    }
}
