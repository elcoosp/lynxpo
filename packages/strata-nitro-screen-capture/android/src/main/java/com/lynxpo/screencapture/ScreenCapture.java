// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;

import android.content.Context;
import android.view.WindowManager;

/**
 * Android runtime twin of ScreenCapture (expo-screen-capture). On Android, preventing
 * screen capture maps to setting {@code FLAG_SECURE} on the host window; allowing clears it.
 * The explorer host {@code LynxViewShellActivity} is an Activity, so {@code mContext} supports
 * {@code getWindow()}.
 */
public class ScreenCapture {
  private final android.content.Context mContext;

  public ScreenCapture(android.content.Context context) {
    this.mContext = context;
  }

  public boolean isAvailableAsync() {
    return true;
  }

  public boolean preventScreenCapture() {
    if (mContext instanceof android.app.Activity) {
      ((android.app.Activity) mContext)
          .getWindow()
          .addFlags(WindowManager.LayoutParams.FLAG_SECURE);
    }
    return true;
  }

  public boolean allowScreenCapture() {
    if (mContext instanceof android.app.Activity) {
      ((android.app.Activity) mContext)
          .getWindow()
          .clearFlags(WindowManager.LayoutParams.FLAG_SECURE);
    }
    return true;
  }

  public WritableMap permissionsAsync() {
    WritableMap map = Arguments.createMap();
    map.putBoolean("granted", true);
    map.putString("status", "granted");
    map.putBoolean("canAskAgain", true);
    map.putString("expires", "never");
    return map;
  }

  public WritableMap requestPermissionsAsync() {
    WritableMap map = Arguments.createMap();
    map.putBoolean("granted", true);
    map.putString("status", "granted");
    map.putBoolean("canAskAgain", true);
    map.putString("expires", "never");
    return map;
  }
}
