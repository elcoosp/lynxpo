// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.pedometer

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import com.lynx.jsbridge.LynxMethod
import com.lynx.jsbridge.LynxNativeModule
import com.lynx.tasm.behavior.LynxContext
import com.lynx.jsbridge.Arguments
import com.lynx.react.bridge.WritableMap
import com.strata.pedometer.generated.PedometerModuleSpec

/**
 * Kotlin shim for the pedometer module (integration tranche, M8
 * module authored without a legacy twin). Availability is the real
 * `TYPE_STEP_COUNTER` check. Android exposes only the since-boot
 * step counter (no historical range query), so a sensor listener
 * maintains the latest snapshot and `getStepCountAsync` returns it
 * (0 until the first event arrives) — the start/end arguments are
 * accepted for spec parity. Step events land with the native event
 * bridge, so listener registration is a no-op. Permission
 * readback reflects `ACTIVITY_RECOGNITION` (requesting needs an
 * Activity, which the bridge context does not provide, so the
 * request returns the current snapshot).
 */
@LynxNativeModule(name = "PedometerModule")
class PedometerModule(context: LynxContext) : PedometerModuleSpec(context) {

  private var latestSteps = 0
  private var listening = false

  private val stepListener =
    object : SensorEventListener {
      override fun onSensorChanged(event: SensorEvent) {
        latestSteps = event.values.firstOrNull()?.toInt() ?: latestSteps
      }

      override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) {}
    }

  @LynxMethod
  override fun isAvailableAsync(): Any = stepSensor() != null

  @LynxMethod
  override fun getStepCountAsync(startDate: String, endDate: String): Any {
    ensureListening()
    return Arguments.createMap().apply {
      putInt("steps", latestSteps)
    }
  }

  @LynxMethod
  override fun getPermissionsAsync(): Any = permissionSnapshot()

  @LynxMethod
  override fun requestPermissionsAsync(): Any = permissionSnapshot()

  @LynxMethod
  override fun addListener(eventName: String) {}

  @LynxMethod
  override fun removeListeners(count: Double) {}

  private fun stepSensor(): Sensor? {
    val sm = mContext.getSystemService(Context.SENSOR_SERVICE) as? SensorManager
    return sm?.getDefaultSensor(Sensor.TYPE_STEP_COUNTER)
  }

  private fun ensureListening() {
    if (listening) return
    val sm = mContext.getSystemService(Context.SENSOR_SERVICE) as? SensorManager ?: return
    val sensor = sm.getDefaultSensor(Sensor.TYPE_STEP_COUNTER) ?: return
    sm.registerListener(stepListener, sensor, SensorManager.SENSOR_DELAY_NORMAL)
    listening = true
  }

  private fun permissionSnapshot(): WritableMap {
    val granted =
      mContext.checkSelfPermission(Manifest.permission.ACTIVITY_RECOGNITION) ==
        PackageManager.PERMISSION_GRANTED
    return Arguments.createMap().apply {
      putString("status", if (granted) "granted" else "undetermined")
      putBoolean("granted", granted)
      putBoolean("canAskAgain", !granted)
    }
  }
}
