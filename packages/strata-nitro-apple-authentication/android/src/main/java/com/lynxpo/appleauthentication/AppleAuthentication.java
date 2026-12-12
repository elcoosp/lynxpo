// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.appleauthentication;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;

import android.content.Context;

/**
 * Android runtime twin of AppleAuthentication (expo-apple-authentication).
 * Sign in with Apple is an iOS-only capability with no Android equivalent, so
 * the Android twin reports that honestly instead of returning fake data.
 * The real implementation lives in the iOS twin (AppleAuthentication.m).
 */
public class AppleAuthentication {
  private final android.content.Context mContext;

  public AppleAuthentication(android.content.Context context) {
    this.mContext = context;
  }

    public boolean isAvailableAsync() {
    // No Apple identity platform on Android.
    return false;
  }

    public Object credentialAsync(String options) {
    WritableMap map = Arguments.createMap();
    map.putBoolean("available", false);
    map.putString("error", "Sign in with Apple is only available on iOS.");
    map.putString("source", "android-unsupported");
    return map;
  }

    public Object credentialStateAsync(String user) {
    return "unsupported";
  }
}
