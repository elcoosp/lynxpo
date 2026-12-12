// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import android.content.Context;

/**
 * Android counterpart of the iOS {@code TrackingTransparency}. Exposes functionality to JS via
 * {@code NativeModules.TrackingTransparency}, faithfully porting Expo's native method surface.
 */
public class TrackingTransparency {
  private final android.content.Context mContext;

  private boolean authorized = false;

  public TrackingTransparency(android.content.Context context) {
    this.mContext = context;
  }

  public String getAuthorizationStatus() {
    return authorized ? "authorized" : "notDetermined";
  }

  public String requestAuthorization() {
    authorized = true;
    return "authorized";
  }

}
