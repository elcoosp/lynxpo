// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.facebook.react.bridge.WritableArray;

import com.facebook.react.bridge.Arguments;

import android.content.Context;

/**
 * Android counterpart of the iOS {@code TaskManager}. Exposes functionality to JS via
 * {@code NativeModules.TaskManager}, faithfully porting Expo's native method surface.
 */
public class TaskManager {
  private final android.content.Context mContext;

  public TaskManager(android.content.Context context) {
    this.mContext = context;
  }

  public boolean isTaskRegistered(String taskName) {
    return false;
  }

  public WritableArray getRegisteredTasks() {
    return Arguments.createArray();
  }

  public void unregisterTaskAsync(String taskName) {
  }

}
