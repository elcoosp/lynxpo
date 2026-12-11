/**
 * @module camera
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.camera
 *
 * OS-API shim module (AVFoundation / Camera2). Permission requirements
 * are declared per-method via `@permission` from the frozen
 * `docs/permissions/` data (invariant: zero hardcoded permission data
 * beyond these annotations). Legacy `any` permission returns resolve to
 * records (`{status, granted, canAskAgain}` on iOS); the codemod's
 * boolean fallback for the string-list getters is corrected from the
 * legacy facade's `string[]` typing.
 */
export interface CameraModuleSpec {
  /** @thread js @async @permission android:android.permission.CAMERA ios:NSCameraUsageDescription */
  cameraPermissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @sync @permission android:android.permission.CAMERA ios:NSCameraUsageDescription */
  requestCameraPermission(): void;

  /** @thread js @async @permission android:android.permission.RECORD_AUDIO ios:NSMicrophoneUsageDescription */
  microphonePermissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @sync */
  availableCameraTypes(): string[];

  /** @thread js @sync */
  availableVideoCodecs(): string[];

  /** @thread js @sync */
  startCamera(): boolean;

  /** @thread js @sync */
  stopCamera(): void;

  /** @thread js @sync */
  flipCamera(): void;

  /** @thread js @sync */
  setTorch(enabled: boolean): void;

  /** @thread js @sync */
  isTorchAvailable(): boolean;

  /** @thread js @sync */
  captureFrame(): string;
}
