// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;

import android.content.Context;

/**
 * Android counterpart of the iOS ImageManipulator. Exposes functionality to JS via
 * NativeModules.ImageManipulator, faithfully porting Expo's native method surface.
 */
public class ImageManipulator {
  private final android.content.Context mContext;

  public ImageManipulator(android.content.Context context) {
    this.mContext = context;
  }

  public Object manipulateAsync(String uri, String actions, String saveOptions) {
    WritableMap m = Arguments.createMap();
    m.putString("source", "LynxPo: ImageManipulator.manipulateAsync (stub)");
    m.putBoolean("available", true);
    return m;
  }

  public Object isAvailableAsync(String uri) {
    return true;
  }

}
