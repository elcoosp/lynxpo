/**
 * @module image-picker
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.imagepicker
 *
 * OS-API shim module (UIImagePickerController / ACTION_PICK + camera
 * intent). Permission requirements are declared per-method via
 * `@permission` from the frozen `docs/permissions/` data. The legacy
 * callback-style `*Async(cb)` methods resolve to Promises here (the
 * legacy facade already wrapped them that way); picker presentation
 * runs on the main thread. Launch results are records
 * (`{cancelled, uri?, error?}`).
 */
export interface ImagePickerModuleSpec {
  /** @thread js @sync @permission android:android.permission.CAMERA ios:NSCameraUsageDescription */
  getCameraPermissions(): Record<string, unknown>;

  /** @thread js @sync @permission android:android.permission.READ_MEDIA_IMAGES ios:NSPhotoLibraryUsageDescription */
  getMediaLibraryPermissions(): Record<string, unknown>;

  /** @thread js @async @permission android:android.permission.CAMERA ios:NSCameraUsageDescription */
  getCameraPermissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @async @permission android:android.permission.READ_MEDIA_IMAGES ios:NSPhotoLibraryUsageDescription */
  getMediaLibraryPermissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread main @async @permission android:android.permission.READ_MEDIA_IMAGES ios:NSPhotoLibraryUsageDescription */
  launchImageLibraryAsync(): Promise<Record<string, unknown>>;

  /** @thread main @async @permission android:android.permission.CAMERA ios:NSCameraUsageDescription */
  launchCameraAsync(): Promise<Record<string, unknown>>;
}
