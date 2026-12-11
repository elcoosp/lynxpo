# screen-capture W3 port brief

## Legacy surface

- `packages/modules/screen-capture/types/index.d.ts`:
  `isAvailableAsync(): boolean`, `preventScreenCapture(): boolean`,
  `allowScreenCapture(): boolean`, `permissionsAsync(): any`,
  `requestPermissionsAsync(): any`. Native registration name is
  `ScreenCapture`.
- Twins toggle secure-window capture protection and report stub
  permission records synchronously (legacy facade keeps every method
  synchronous despite the `Async` names).

## Target

- Spec: `packages/modules/screen-capture/spec/screen-capture.spec.ts`
  with `@native-package com.lynxpo.screencapture` and
  `@native ScreenCapture`; all `@sync` per facade evidence.
  No Rust core (Class B).
- Package: `@strata/screen-capture` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (5 methods).
- Playground `screenCaptureInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
