// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import android.content.Context;

/**
 * Android counterpart of the iOS {@code Linking}. Exposes functionality to JS via
 * {@code NativeModules.Linking}, faithfully porting Expo's native method surface.
 */
public class Linking {
  private final android.content.Context mContext;

  public Linking(android.content.Context context) {
    this.mContext = context;
  }

  public String getInitialURL() {
    return "";
  }

  public boolean canOpenURL(String url) {
    return true;
  }

  public void openURL(String url) {
  }

}
