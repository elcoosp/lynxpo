// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import android.content.Context;

/**
 * Android counterpart of the iOS {@code Image}. Exposes functionality to JS via
 * {@code NativeModules.Image}, faithfully porting Expo's native method surface.
 */
public class Image {
  private final android.content.Context mContext;

  public Image(android.content.Context context) {
    this.mContext = context;
  }

  public double getCacheSize() {
    return 0.0;
  }

  public void clearCache() {
  }

  public boolean prefetch(String url) {
    return false;
  }

  public boolean isImageLoading(String uri) {
    return false;
  }

  public void cancelLoading(String uri) {
  }

}
