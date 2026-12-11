# screen-orientation W3 port brief

## Legacy surface

- `packages/modules/screen-orientation/types/index.d.ts`: sync
  `getOrientation`/`getOrientationLock` (numbers),
  `supportsOrientationLock` (boolean); async variants typed
  `Promise<void>` in `types/` but `Promise<number>`/`Promise<boolean>`
  in the legacy facade; `lockAsync`/`unlockAsync`/`lockPlatformAsync`;
  `addListener`/`removeListeners`.
- Twins wrap `UIDevice` orientation notifications (iOS, main thread)
  and `ActivityInfo` requestedOrientation (Android).

## Target

- Spec: `packages/modules/screen-orientation/spec/screen-orientation.spec.ts`
  with `@native-package com.lynxpo.screenorientation`; async getter
  returns follow the legacy facade (`Promise<number>`/`Promise<boolean>`).
  No Rust core (Class B).
- Package: `@strata/screen-orientation` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (11 methods).
- Playground `screenOrientationInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
