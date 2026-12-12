// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.facebook.react.bridge.WritableArray;

import com.facebook.react.bridge.Arguments;

import android.content.Context;
import android.graphics.Typeface;
import java.util.HashSet;
import java.util.Set;

/**
 * Android counterpart of the iOS {@code FontModule}. Exposes font loading to JS via
 * {@code NativeModules.FontModule}, faithfully porting the native method surface of
 * Expo's {@code expo-font} (latest) module. Method names MUST match the iOS
 * methodLookup keys so the shared {@code @lynxpo/mods-font} accessors resolve on both
 * platforms.
 */
public class FontModule {
  private final android.content.Context mContext;

  private static final Set<String> sLoadedFonts = new HashSet<>();

  public FontModule(android.content.Context context) {
    this.mContext = context;
  }

  public boolean isLoaded(String fontFamily) {
    return fontFamily != null && sLoadedFonts.contains(fontFamily);
  }

  public WritableArray loadedFonts() {
    WritableArray array = Arguments.createArray();
    for (String family : sLoadedFonts) {
      array.pushString(family);
    }
    return array;
  }

  public String processFontFamily(String fontFamily) {
    // Faithful to expo-font: on native platforms this is an identity transform.
    return fontFamily != null ? fontFamily : "";
  }

  public void loadAsync(String fontFamily) {
    if (fontFamily != null) {
      sLoadedFonts.add(fontFamily);
    }
  }
}
