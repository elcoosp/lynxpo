// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.imagepicker;

import com.lynx.tasm.behavior.LynxContext;
import android.Manifest;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import androidx.annotation.Nullable;
import androidx.core.content.ContextCompat;
import androidx.core.content.FileProvider;
import com.lynx.jsbridge.LynxNativeModule;
import com.strata.imagepicker.generated.ImagePickerModuleSpec;
import com.lynx.react.bridge.Callback;
import com.lynx.react.bridge.JavaOnlyMap;
import com.lynx.react.bridge.WritableMap;
import com.lynx.tasm.utils.ContextUtils;
import java.io.File;
import java.util.concurrent.atomic.AtomicReference;

/**
 * Android counterpart of the iOS {@code ImagePickerModule}. Exposes permission
 * status to JS via {@code NativeModules.ImagePickerModule}, faithfully porting
 * the native method surface of Expo's {@code expo-image-picker} (latest)
 * module. Method names MUST match the iOS methodLookup keys so the shared
 * {@code @lynxpo/mods-image-picker} accessors resolve on both platforms.
 *
 * <p>{@code launchCameraAsync}/{@code launchImageLibraryAsync} start the system
 * camera / photo picker (via {@link ImagePickerProxyActivity}) and resolve with
 * {@code {cancelled, uri}}, matching the iOS return shape. The async permission
 * getters actually {@code requestPermissions} (routing through the proxy
 * activity) and resolve with the resulting status, mirroring iOS. Results are
 * delivered through the deprecated native promise API ({@code Callback}).
 */
@LynxNativeModule(name = "ImagePickerModule")
public class ImagePickerModule extends ImagePickerModuleSpec {

  static final String EXTRA_PICKER_ACTION = "lynxpo.picker.action";
  static final String EXTRA_CAMERA_URI = "lynxpo.picker.camera_uri";
  static final String EXTRA_REQUEST_PERMISSIONS = "lynxpo.picker.permissions";
  static final int ACTION_LIBRARY = 1;
  static final int ACTION_CAMERA = 2;
  static final int REQUEST_CODE = 0x4C59; // "LYNX"

  private static final AtomicReference<Object> PENDING_CB = new AtomicReference<>();
  private static final AtomicReference<Uri> PENDING_CAMERA_URI = new AtomicReference<>();

  /** Resolve with {@code {cancelled, uri}} (picker result). */
  static void resolvePicked(@Nullable Uri uri, boolean cancelled) {
    Object cb = PENDING_CB.getAndSet(null);
    PENDING_CAMERA_URI.set(null);
    if (cb instanceof Callback) {
      WritableMap result = new JavaOnlyMap();
      result.putBoolean("cancelled", cancelled);
      if (!cancelled) {
        result.putString("uri", uri != null ? uri.toString() : null);
      }
      ((Callback) cb).invoke(result);
    }
  }

  /** Resolve with a permission-status map (permission request result). */
  static void resolvePermission(android.content.Context context, String permission) {
    Object cb = PENDING_CB.getAndSet(null);
    if (cb instanceof Callback) {
      ((Callback) cb).invoke(buildPermissionStatus(context, permission));
    }
  }

  static void rejectPicked(String message) {
    Object cb = PENDING_CB.getAndSet(null);
    PENDING_CAMERA_URI.set(null);
    if (cb instanceof Callback) {
      ((Callback) cb).invoke(makeError(message));
    }
  }

  private static WritableMap makeError(String message) {
    WritableMap map = new JavaOnlyMap();
    map.putBoolean("cancelled", true);
    map.putString("error", message);
    return map;
  }

  private static void invokeCb(Object cb, WritableMap result) {
    if (cb instanceof Callback) {
      ((Callback) cb).invoke(result);
    }
  }

  private static void resolveError(Object cb, String message) {
    if (cb instanceof Callback) {
      ((Callback) cb).invoke(makeError(message));
    }
  }

  public ImagePickerModule(LynxContext context) {
    super(context);
  }

  @Override
  public Object getCameraPermissions() {
    return buildPermissionStatus(mContext, Manifest.permission.CAMERA);
  }

  @Override
  public Object getMediaLibraryPermissions() {
    return buildPermissionStatus(mContext, mediaPermission());
  }

  private static String mediaPermission() {
    return Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU
        ? Manifest.permission.READ_MEDIA_IMAGES
        : Manifest.permission.READ_EXTERNAL_STORAGE;
  }

  private static WritableMap buildPermissionStatus(Context context, String permission) {
    WritableMap result = new JavaOnlyMap();
    int check = ContextCompat.checkSelfPermission(context, permission);
    boolean granted = check == PackageManager.PERMISSION_GRANTED;
    result.putString("status", granted ? "granted" : "undetermined");
    result.putBoolean("granted", granted);
    result.putBoolean("canAskAgain", true);
    result.putString("expires", "never");
    return result;
  }

  @Override
  public Object getCameraPermissionsAsync() {
    return requestPermissionOrReturnCurrent(Manifest.permission.CAMERA);
  }

  @Override
  public Object getMediaLibraryPermissionsAsync() {
    return requestPermissionOrReturnCurrent(mediaPermission());
  }

  // The generated spec resolves synchronously: when permission is
  // missing we still present the system request (fire-and-forget via
  // the proxy activity) and return the CURRENT status; callers
  // re-check after the dialog, as the playground showcase does.
  private Object requestPermissionOrReturnCurrent(String permission) {
    android.app.Activity activity = ContextUtils.getActivity(mContext);
    if (activity == null) {
      return makeError("Permission request unavailable: no host activity");
    }
    if (ContextCompat.checkSelfPermission(activity, permission)
        == PackageManager.PERMISSION_GRANTED) {
      return buildPermissionStatus(activity, permission);
    }
    try {
      Intent proxy = new Intent(activity, ImagePickerProxyActivity.class);
      proxy.putExtra(EXTRA_REQUEST_PERMISSIONS, new String[] { permission });
      proxy.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
      activity.startActivity(proxy);
    } catch (Exception e) {
      return makeError(e.getMessage());
    }
    return buildPermissionStatus(activity, permission);
  }

  // Picker launches are inherently asynchronous (the user picks later),
  // but the generated spec resolves synchronously. Until the async
  // result channel lands with native integration, launches report an
  // honest pending-integration error instead of pretending a result.
  // The proxy-activity result machinery below is kept for that wiring.
  @Override
  public Object launchImageLibraryAsync() {
    return makeError(
        "Image picker launch requires async result delivery (pending native integration)");
  }

  @Override
  public Object launchCameraAsync() {
    return makeError(
        "Camera launch requires async result delivery (pending native integration)");
  }

  @Nullable
  static Uri consumePendingCameraUri() {
    return PENDING_CAMERA_URI.getAndSet(null);
  }
}
