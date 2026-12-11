// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.lynx.tasm.behavior.LynxContext;
import android.content.Context;
import android.os.Build;
import android.os.VibrationEffect;
import android.os.Vibrator;
import com.lynx.jsbridge.LynxMethod;
import com.lynx.jsbridge.LynxModule;
import com.lynx.jsbridge.LynxNativeModule;
import com.strata.haptics.generated.HapticsModuleSpec;

/**
 * Android counterpart of the iOS {@code HapticsModule}. Exposes haptic feedback
 * to JS via {@code NativeModules.HapticsModule}, implementing the Strata
 * spec surface ({@code impact}/{@code notification}/{@code selection}/
 * {@code supportsHaptics}) generated from `spec/haptics.spec.ts`.
 */
@LynxNativeModule(name = "HapticsModule")
public class HapticsModule extends HapticsModuleSpec {

  public HapticsModule(LynxContext context) {
    super(context);
  }

  @LynxMethod
  @Override
  public void impact(String style) {
    Vibrator vibrator = vibrator();
    if (vibrator == null) {
      return;
    }
    long duration;
    int amplitude;
    switch (style == null ? "" : style) {
      case "heavy":
        duration = 50;
        amplitude = 255;
        break;
      case "rigid":
        duration = 20;
        amplitude = 255;
        break;
      case "soft":
        duration = 40;
        amplitude = 80;
        break;
      case "medium":
        duration = 35;
        amplitude = 120;
        break;
      case "light":
      default:
        duration = 20;
        amplitude = 60;
        break;
    }
    vibrate(vibrator, duration, amplitude);
  }

  @LynxMethod
  @Override
  public void notification(String kind) {
    Vibrator vibrator = vibrator();
    if (vibrator == null) {
      return;
    }
    switch (kind == null ? "" : kind) {
      case "success":
        vibrate(vibrator, new long[] {0, 30, 60, 30}, -1);
        break;
      case "warning":
        vibrate(vibrator, new long[] {0, 30, 60, 30, 60, 30}, -1);
        break;
      case "error":
        vibrate(vibrator, new long[] {0, 40, 50, 40, 50, 40}, -1);
        break;
      default:
        vibrate(vibrator, 30, 120);
        break;
    }
  }

  @LynxMethod
  @Override
  public void selection() {
    Vibrator vibrator = vibrator();
    if (vibrator == null) {
      return;
    }
    vibrate(vibrator, 15, 40);
  }

  @LynxMethod
  @Override
  public Object supportsHaptics() {
    Vibrator vibrator = vibrator();
    return vibrator != null && vibrator.hasVibrator();
  }

  private Vibrator vibrator() {
    return (Vibrator) mContext.getSystemService(Context.VIBRATOR_SERVICE);
  }

  private void vibrate(Vibrator vibrator, long duration, int amplitude) {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      vibrator.vibrate(VibrationEffect.createOneShot(duration, amplitude));
    } else {
      // method deprecated in API 26
      vibrator.vibrate(duration);
    }
  }

  private void vibrate(Vibrator vibrator, long[] pattern, int repeat) {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      vibrator.vibrate(VibrationEffect.createWaveform(pattern, repeat));
    } else {
      vibrator.vibrate(pattern, repeat);
    }
  }
}
