// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.facebook.react.bridge.WritableArray;

import com.facebook.react.bridge.Arguments;

import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
import android.net.Uri;
import java.util.ArrayList;
import java.util.List;

/**
 * Android counterpart of the iOS {@code MailComposerModule}. Exposes mail
 * composition to JS via {@code NativeModules.MailComposerModule}, faithfully
 * porting the native method surface of Expo's {@code expo-mail-composer}
 * (latest) module. Method names MUST match the iOS methodLookup keys so the
 * shared {@code @lynxpo/mods-mail-composer} accessors resolve on both
 * platforms.
 */
public class MailComposerModule {
  private final android.content.Context mContext;

  public MailComposerModule(android.content.Context context) {
    this.mContext = context;
  }

  public boolean isAvailable() {
    Intent intent = new Intent(Intent.ACTION_SENDTO, Uri.fromParts("mailto", "", null));
    PackageManager pm = mContext.getPackageManager();
    return intent.resolveActivity(pm) != null;
  }

  public WritableArray getClients() {
    WritableArray clients = Arguments.createArray();
    Intent intent = new Intent(Intent.ACTION_SENDTO, Uri.fromParts("mailto", "", null));
    PackageManager pm = mContext.getPackageManager();
    List<ResolveInfo> resolveInfos =
        pm.queryIntentActivities(intent, PackageManager.MATCH_DEFAULT_ONLY);
    for (ResolveInfo info : resolveInfos) {
      clients.pushString(info.activityInfo.packageName);
    }
    return clients;
  }

  public void compose(String subject, String body, String recipients) {
    Intent intent = new Intent(Intent.ACTION_SENDTO, Uri.fromParts("mailto", "", null));
    if (recipients != null && !recipients.isEmpty()) {
      intent.putExtra(Intent.EXTRA_EMAIL, recipients.split(","));
    }
    if (subject != null) {
      intent.putExtra(Intent.EXTRA_SUBJECT, subject);
    }
    if (body != null) {
      intent.putExtra(Intent.EXTRA_TEXT, body);
    }
    intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
    mContext.startActivity(intent);
  }

  public Object isAvailableAsync() {
    return isAvailable();
  }

  public Object getClientsAsync() {
    return getClients();
  }

  public Object composeAsync(String subject, String body, String recipients) {
    try {
      compose(subject, body, recipients);
      return null;
    } catch (Exception e) {
      throw new RuntimeException(e.getMessage());
    }
  }
}
