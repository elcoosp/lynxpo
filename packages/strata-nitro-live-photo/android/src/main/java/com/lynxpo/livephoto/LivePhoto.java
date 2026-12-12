// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import android.content.Context;

/**
 * Android runtime twin of LivePhoto (expo-live-photo). Live Photos are an
 * iOS-only (PHLivePhoto) concept with no Android equivalent, so the Android
 * twin reports availability honestly rather than faking results. The real
 * implementation lives in the iOS twin (LivePhoto.m).
 */
public class LivePhoto {
  private final android.content.Context mContext;

  public LivePhoto(android.content.Context context) {
    this.mContext = context;
  }

  public Object isAvailableAsync() {
    return false;
  }

  public Object isLivePhotoAsync(String path) {
    return false;
  }

  public Object saveLivePhotoAsync(String video, String photo) {
    return false;
  }
}
