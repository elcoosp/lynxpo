# live-photo W4 port brief

## Legacy surface

- `packages/modules/live-photo/types/index.d.ts`:
  `isAvailableAsync(): Promise<boolean>`,
  `isLivePhotoAsync(path): Promise<boolean>`,
  `saveLivePhotoAsync(video, photo): Promise<boolean>`. Native
  registration name is `LivePhoto`.
- Twins detect/save live photos (PHLivePhoto / motion-photo handling);
  the legacy facade casts the passthroughs to Promises.

## Target

- Spec: `packages/modules/live-photo/spec/live-photo.spec.ts` with
  `@native-package com.lynxpo.livephoto` and `@native LivePhoto`;
  all `@async` booleans per types + facade. No Rust core (Class B).
- Package: `@strata/live-photo` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (3 methods).
- Playground `live-photoInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
