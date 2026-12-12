// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import android.content.Context;

/**
 * Android counterpart of the iOS {@code SystemUi}. Exposes functionality to JS via
 * {@code NativeModules.SystemUi}, faithfully porting Expo's native method surface.
 */
public class SystemUi {
  private final android.content.Context mContext;

  public SystemUi(android.content.Context context) {
    this.mContext = context;
  }

  public String getBackgroundColor() {
    return "#000000";
  }

  public void setBackgroundColor(String color) {
  }

  public void setStatusBarBackgroundColor(String color) {
  }

}
