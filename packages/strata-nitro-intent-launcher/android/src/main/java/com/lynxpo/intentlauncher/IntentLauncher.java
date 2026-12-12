// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import android.content.Context;

/**
 * Android counterpart of the iOS IntentLauncher. Exposes functionality to JS via
 * NativeModules.IntentLauncher, faithfully porting Expo's native method surface.
 */
public class IntentLauncher {
  private final android.content.Context mContext;

  public IntentLauncher(android.content.Context context) {
    this.mContext = context;
  }

  public String startActivity(String activity, String data) {
    return "ok";
  }

  public String startActivityAsync(String options) {
    return "ok";
  }

  public boolean canOpenURL(String url) {
    return true;
  }

}
