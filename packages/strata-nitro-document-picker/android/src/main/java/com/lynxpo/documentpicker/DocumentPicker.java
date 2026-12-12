// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;

import android.content.Context;

/**
 * Android counterpart of the iOS DocumentPicker. Exposes functionality to JS via
 * NativeModules.DocumentPicker, faithfully porting Expo's native method surface.
 */
public class DocumentPicker {
  private final android.content.Context mContext;

  public DocumentPicker(android.content.Context context) {
    this.mContext = context;
  }

  public WritableMap documentAsync(String options) {
    WritableMap m = Arguments.createMap();
    m.putString("source", "LynxPo: DocumentPicker.documentAsync (stub)");
    m.putBoolean("available", true);
    return m;
  }

  public boolean isAvailableAsync() {
    return true;
  }

}
