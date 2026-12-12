// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.receivesharing;

import com.facebook.react.bridge.WritableArray;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;

import android.content.Context;
import android.content.SharedPreferences;
import org.json.JSONArray;
import org.json.JSONObject;

public class ReceiveSharingModule {
  private final android.content.Context mContext;

  private final SharedPreferences prefs;

  public ReceiveSharingModule(android.content.Context context) {
    this.mContext = context;
    prefs = mContext.getSharedPreferences("lynxpo_receive_sharing", Context.MODE_PRIVATE);
  }

  public Object getInitialIntentAsync() {
    String raw = prefs.getString("intent", null);
    if (raw == null) {
      return null;
    }
    try {
      JSONObject json = new JSONObject(raw);
      WritableMap out = Arguments.createMap();
      out.putString("action", json.optString("action", ""));
      out.putString("type", json.optString("type", ""));
      out.putString("text", json.optString("text", ""));
      out.putString("url", json.optString("url", ""));
      JSONArray files = json.optJSONArray("files");
      WritableArray array = Arguments.createArray();
      if (files != null) {
        for (int i = 0; i < files.length(); i++) {
          array.pushString(files.optString(i, ""));
        }
      }
      out.putArray("files", array);
      return out;
    } catch (Exception ignored) {
      return null;
    }
  }

  public boolean hasIntentAsync() {
    return prefs.contains("intent");
  }

  public Object addListener(String event) {
    return null;
  }
}
