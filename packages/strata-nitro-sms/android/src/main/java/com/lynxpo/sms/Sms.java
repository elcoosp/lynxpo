// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import android.content.Context;

/**
 * Android counterpart of the iOS {@code Sms}. Exposes functionality to JS via
 * {@code NativeModules.Sms}, faithfully porting Expo's native method surface.
 */
public class Sms {
  private final android.content.Context mContext;

  public Sms(android.content.Context context) {
    this.mContext = context;
  }

  public boolean isAvailable() {
    return true;
  }

  public void sendSMS(Object addresses, String message) {
  }

}
