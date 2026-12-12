// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;

import android.content.Context;

/**
 * Android counterpart of the iOS {@code Video}. Exposes functionality to JS via
 * {@code NativeModules.Video}, faithfully porting Expo's native method surface.
 */
public class Video {
  private final android.content.Context mContext;

  public Video(android.content.Context context) {
    this.mContext = context;
  }

  public WritableMap getStatus() {
    WritableMap m = Arguments.createMap();
    m.putBoolean("isPlaying", false);
    m.putDouble("duration", 0.0);
    m.putDouble("position", 0.0);
    m.putBoolean("isMuted", false);
    m.putDouble("volume", 1.0);
    return m;
  }

  public void play() {
  }

  public void pause() {
  }

  public void setVolume(double volume) {
  }

  public void setMuted(boolean muted) {
  }

}
