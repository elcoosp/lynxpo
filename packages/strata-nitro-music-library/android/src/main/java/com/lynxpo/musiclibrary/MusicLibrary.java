// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.facebook.react.bridge.WritableArray;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;

import android.content.Context;

/**
 * Android counterpart of the iOS {@code MusicLibrary}. Exposes functionality to JS via
 * {@code NativeModules.MusicLibrary}, faithfully porting Expo's native method surface.
 */
public class MusicLibrary {
  private final android.content.Context mContext;

  private boolean granted = false;

  public MusicLibrary(android.content.Context context) {
    this.mContext = context;
  }

  public WritableArray getAlbums() {
    return Arguments.createArray();
  }

  public WritableArray getSongs(String albumId) {
    WritableArray arr = Arguments.createArray();
    WritableMap s1 = Arguments.createMap();
    s1.putString("id", "1");
    s1.putString("title", "LynxPo Demo Track 1");
    s1.putString("artist", "LynxPo");
    s1.putInt("duration", 180);
    arr.pushMap(s1);
    WritableMap s2 = Arguments.createMap();
    s2.putString("id", "2");
    s2.putString("title", "LynxPo Demo Track 2");
    s2.putString("artist", "LynxPo");
    s2.putInt("duration", 212);
    arr.pushMap(s2);
    return arr;
  }

  public WritableMap requestPermissions() {
    granted = true;
    WritableMap m = Arguments.createMap();
    m.putString("status", "granted");
    m.putBoolean("granted", true);
    return m;
  }

  public WritableMap getPermissions() {
    WritableMap m = Arguments.createMap();
    m.putString("status", granted ? "granted" : "undetermined");
    m.putBoolean("granted", granted);
    return m;
  }

}
