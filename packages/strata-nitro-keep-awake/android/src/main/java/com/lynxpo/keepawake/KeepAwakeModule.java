// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import android.content.Context;
import android.view.WindowManager;

/**
 * Android counterpart of the iOS {@code KeepAwakeModule}. Exposes screen-keep
 * to JS via {@code NativeModules.KeepAwakeModule}, faithfully porting the
 * native method surface of Expo's {@code expo-keep-awake} (latest) module.
 * Method names MUST match the iOS methodLookup keys so the shared {@code
 * @strata/keep-awake} accessors resolve on both platforms.
 *
 * <p>Expo wraps these in async TS helpers; the underlying native calls are
 * synchronous commands, so they are exposed here as synchronous {@link
 * LynxMethod}s.
 */
public class KeepAwakeModule {
  private final android.content.Context mContext;

  private boolean activated = false;

  public KeepAwakeModule(android.content.Context context) {
    this.mContext = context;
  }

  public void activate() {
    activated = true;
    applyFlag(true);
  }

  public void deactivate() {
    activated = false;
    applyFlag(false);
  }

  public boolean isActivated() {
    return activated;
  }

  private void applyFlag(boolean keepOn) {
    android.app.Activity activity = getActivity();
    if (activity == null) {
      return;
    }
    activity.runOnUiThread(() -> {
      if (keepOn) {
        activity.getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
      } else {
        activity.getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
      }
    });
  }

  private android.app.Activity getActivity() {
    if (mContext instanceof android.app.Activity) {
      return (android.app.Activity) mContext;
    }
    return null;
  }

  public Object activateAsync() {
    activate();
    return null;
  }
  public Object deactivateAsync() {
    deactivate();
    return null;
  }
  public Object isActivatedAsync() {
    return isActivated();
  }
}
