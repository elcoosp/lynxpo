// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;

import android.content.Context;
import android.hardware.Sensor;
import android.hardware.SensorEvent;
import android.hardware.SensorEventListener;
import android.hardware.SensorManager;

/**
 * Android counterpart of the iOS {@code SensorsModule}. Exposes raw motion
 * sensor readings to JS via {@code NativeModules.SensorsModule}, faithfully
 * porting the native method surface of Expo's {@code expo-sensors} (latest)
 * module. Method names MUST match the iOS {@code methodLookup} keys so the
 * shared {@code @lynxpo/mods-sensors} accessors resolve on both platforms.
 *
 * <p>Sensor APIs ({@code SensorManager}, {@code Sensor.TYPE_ACCELEROMETER},
 * {@code Sensor.TYPE_GYROSCOPE}) live in {@code android.hardware} since API 1,
 * so they are available on every supported compile level — no reflection or
 * API23+ symbols required. Each reading is sampled synchronously on demand
 * (single-frame poll), which is the faithful native primitive expo-sensors
 * builds its async subscriptions on.
 */
public class SensorsModule {
  private final android.content.Context mContext;

  public SensorsModule(android.content.Context context) {
    this.mContext = context;
  }

  private SensorManager getSensorManager() {
    return (SensorManager) mContext.getSystemService(Context.SENSOR_SERVICE);
  }

  private WritableMap sampleSensor(int sensorType) {
    WritableMap result = Arguments.createMap();
    result.putDouble("x", 0d);
    result.putDouble("y", 0d);
    result.putDouble("z", 0d);
    SensorManager sm = getSensorManager();
    if (sm == null) {
      return result;
    }
    Sensor sensor = sm.getDefaultSensor(sensorType);
    if (sensor == null) {
      return result;
    }
    // Single-frame synchronous poll: register, wait one loop for the first
    // event, then unregister. SensorManager delivers on the looper thread.
    final Object[] sample = new Object[1];
    SensorEventListener listener =
        new SensorEventListener() {
                    public void onSensorChanged(SensorEvent event) {
            synchronized (sample) {
              if (sample[0] == null && event != null && event.values.length >= 3) {
                WritableMap m = Arguments.createMap();
                m.putDouble("x", (double) event.values[0]);
                m.putDouble("y", (double) event.values[1]);
                m.putDouble("z", (double) event.values[2]);
                sample[0] = m;
                synchronized (sample) {
                  sample.notifyAll();
                }
              }
            }
          }

                    public void onAccuracyChanged(Sensor sensor, int accuracy) {}
        };
    try {
      sm.registerListener(listener, sensor, SensorManager.SENSOR_DELAY_NORMAL);
      synchronized (sample) {
        if (sample[0] == null) {
          sample.wait(200);
        }
      }
    } catch (Exception ignored) {
      // sensor polling is best-effort; fall back to zeros
    } finally {
      try {
        sm.unregisterListener(listener);
      } catch (Exception ignored) {
      }
    }
    if (sample[0] instanceof WritableMap) {
      return (WritableMap) sample[0];
    }
    return result;
  }

  public WritableMap getAccelerometer() {
    return sampleSensor(Sensor.TYPE_ACCELEROMETER);
  }

  public WritableMap getGyroscope() {
    return sampleSensor(Sensor.TYPE_GYROSCOPE);
  }

  public boolean isAvailable() {
    SensorManager sm = getSensorManager();
    if (sm == null) {
      return false;
    }
    return sm.getDefaultSensor(Sensor.TYPE_ACCELEROMETER) != null
        || sm.getDefaultSensor(Sensor.TYPE_GYROSCOPE) != null;
  }

  public Object getAccelerometerAsync() {
    return getAccelerometer();
  }

  public Object getGyroscopeAsync() {
    return getGyroscope();
  }

  public Object isAvailableAsync() {
    return isAvailable();
  }
}
