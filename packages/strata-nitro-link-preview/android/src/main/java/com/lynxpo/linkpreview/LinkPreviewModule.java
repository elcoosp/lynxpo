// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.linkpreview;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;


public class LinkPreviewModule {
  private final android.content.Context mContext;

  public LinkPreviewModule(android.content.Context context) {
    this.mContext = context;
  }

  public WritableMap generateLinkPreviewAsync(String url) {
    WritableMap map = Arguments.createMap();
    String safeUrl = url == null ? "" : url;
    map.putString("url", safeUrl);
    map.putString("title", safeUrl);
    map.putNull("description");
    map.putArray("images", Arguments.createArray());
    return map;
  }
}
