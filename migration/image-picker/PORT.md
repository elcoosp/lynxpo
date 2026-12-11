# image-picker W3 port brief

## Legacy surface

- `packages/modules/image-picker/types/index.d.ts`:
  `getCameraPermissions(): any`, `getMediaLibraryPermissions(): any`,
  `getCameraPermissionsAsync(cb): void`, `getMediaLibraryPermissionsAsync(cb): void`,
  `launchImageLibraryAsync(cb): void`, `launchCameraAsync(cb): void`
  (callback convention; result maps `{cancelled, uri?, error?}`).
- iOS (`ImagePickerModule.m`): `AVCaptureDevice`/`PHPhotoLibrary` status
  strings (`granted|denied|restricted|limited|undetermined`) →
  `{status, granted, canAskAgain, expires}`; async variants invoke the
  callback with the same map; launches present `UIImagePickerController`
  on the main thread.
- Android (`ImagePickerModule.java` + proxy activity): `CAMERA` /
  `READ_MEDIA_IMAGES` self-permissions → same map shape; launches via
  intent with `onActivityResult` → `{cancelled, uri}` / `{cancelled, error}`.
- The legacy facade wraps the callbacks into Promises.

## Target

- Spec: `packages/modules/image-picker/spec/image-picker.spec.ts` with
  `@native-package com.lynxpo.imagepicker`; `@permission` annotations
  from frozen `docs/permissions/` data (CAMERA/`NSCameraUsageDescription`,
  READ_MEDIA_IMAGES/`NSPhotoLibraryUsageDescription`); launches are
  `@thread main @async`, reads `@thread js`. No Rust core (Class B).
- Package: `@strata/image-picker` dual-engine exports; `src/generated/`
  kept for `check-codegen`; native integration and `com.strata.*`
  namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite.
- Playground `imagePickerInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
