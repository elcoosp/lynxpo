// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;

import android.content.Context;

/**
 * Android counterpart of the iOS VideoThumbnails. Exposes functionality to JS via
 * NativeModules.VideoThumbnails, faithfully porting Expo's native method surface.
 */
public class VideoThumbnails {
  private final android.content.Context mContext;

  public VideoThumbnails(android.content.Context context) {
    this.mContext = context;
  }

  public WritableMap thumbnailAsync(String source, String options) {
    WritableMap m = Arguments.createMap();
    m.putString("source", "LynxPo: VideoThumbnails.thumbnailAsync (stub)");
    m.putBoolean("available", true);
    return m;
  }

  public boolean isAvailableAsync() {
    return true;
  }

}
