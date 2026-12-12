// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;

import android.content.Context;

/**
 * Android counterpart of the iOS BackgroundTask. Exposes functionality to JS via
 * NativeModules.BackgroundTask, faithfully porting Expo's native method surface.
 */
public class BackgroundTask {
  private final android.content.Context mContext;

  public BackgroundTask(android.content.Context context) {
    this.mContext = context;
  }

  public boolean isAvailableAsync() {
    return true;
  }

  public boolean registerTaskAsync(String taskName, String options) {
    return true;
  }

  public boolean unregisterTaskAsync(String taskName) {
    return true;
  }

  public WritableMap getStatus() {
    WritableMap m = Arguments.createMap();
    m.putString("source", "LynxPo: BackgroundTask.getStatusAsync (stub)");
    m.putBoolean("available", true);
    return m;
  }

}
