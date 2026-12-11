# camera W3 port brief

## Legacy surface

- `packages/modules/camera/types/index.d.ts`: `cameraPermissionsAsync(): any`,
  `requestCameraPermission(): void`, `microphonePermissionsAsync(): any`,
  `availableCameraTypes(): any`, `availableVideoCodecs(): any`,
  `startCamera(): boolean`, `stopCamera()`, `flipCamera()`,
  `setTorch(enabled)`, `isTorchAvailable(): boolean`, `captureFrame(): string`.
- iOS (`CameraModule.m`, AVFoundation): permission maps
  `{status, granted, canAskAgain}` from `AVCaptureDevice` authorization;
  codecs `["avc", "hevc", "jpeg", "h264"]`; session control + torch +
  still capture to base64 (`""` when no session/output).
- Android (`CameraModule.java`, Camera2): `CAMERA` self-permission maps;
  camera2 session open/configure, facing flip, torch via capture
  request, JPEG capture to base64 (`""` when absent).
- The legacy facade types permission reads as records and the list
  getters as `string[]`.

## Target

- Spec: `packages/modules/camera/spec/camera.spec.ts` with
  `@native-package com.lynxpo.camera`; per-method `@permission`
  annotations from the frozen `docs/permissions/` data
  (`android.permission.CAMERA`/`RECORD_AUDIO`,
  `NSCameraUsageDescription`/`NSMicrophoneUsageDescription`) — the W3
  camera-permission flow pilot. No Rust core (Class B): logic stays in
  the OS shims.
- Package: `@strata/camera` dual-engine exports; `src/generated/` kept
  for `check-codegen`; native integration and `com.strata.*` namespace
  cutover deferred.

## Acceptance

- Generated dual-engine contract suite (11 methods).
- Playground `cameraInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
