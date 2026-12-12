// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.updates;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;


public class UpdatesModule {
  private final android.content.Context mContext;

  public UpdatesModule(android.content.Context context) {
    this.mContext = context;
  }

  public Object getNativeStateAsync() {
    WritableMap map = Arguments.createMap();
    map.putBoolean("isUpdateAvailable", false);
    map.putBoolean("isEmergencyUpdate", false);
    map.putBoolean("isRollback", false);
    map.putBoolean("checkAutomatically", true);
    map.putString("updateId", "");
    map.putDouble("createdAt", 0);
    return map;
  }

  public Object checkForUpdateAsync() {
    WritableMap map = Arguments.createMap();
    map.putBoolean("isAvailable", false);
    map.putString("reason", "no-remote-config");
    return map;
  }

  public Object fetchUpdateAsync() {
    WritableMap map = Arguments.createMap();
    map.putBoolean("isNew", false);
    map.putNull("manifest");
    map.putNull("error");
    return map;
  }

  public Object isUpdateAvailableAsync() {
    return false;
  }

  public Object reloadAsync() {
    return null;
  }
}
