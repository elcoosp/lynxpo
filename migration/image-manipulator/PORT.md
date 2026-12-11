# image-manipulator W2 port brief

## Legacy surface

- `packages/modules/image-manipulator/types/index.d.ts` declares only
  `isAvailableAsync(uri): boolean` (iOS stub `NO`; Android stub `true`).
- Drift: the Android twin (`ImageManipulator.java`), the Kotlin source and
  the legacy hand-written `src/index.ts` facade also expose
  `manipulateAsync(uri, actions, saveOptions)` (Android returns a stub
  `{source, available: true}` map; iOS has no such method). The playground
  exercises both. The W1 release changeset already flagged the missing
  `manipulateAsync` surface.

## Target

- Spec: `packages/modules/image-manipulator/spec/image-manipulator.spec.ts`
  with `@native-package com.lynxpo.imagemanipulator` and
  `@native ImageManipulator`; full intended surface:
  `manipulateAsync(uri, actions, saveOptions): Promise<Record<...>>` and
  `isAvailableAsync(uri): Promise<boolean>`.
- Core: `crates/strata-m-image-manipulator` on `serde_json` 1.x. It owns
  availability rules (`is_available(uri, exists)`) and plan parsing:
  actions JSON (`["resize","rotate"]` strings or Expo-style
  `[{resize:{width,height}},{rotate:deg},{flip:{horizontal|vertical}},{crop:{...}}]`
  objects) plus save options (`compress` in `0..=1`, `format`
  jpeg/png/webp). Typed `Error`, no panics. Native shims execute the
  validated plan (deferred reconciliation: the iOS twin must grow a
  `manipulateAsync` implementation).
- Package: `@strata/image-manipulator` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Rust core tests: availability matrix, string + object action parsing,
  unknown-action preservation, invalid JSON / out-of-range compress /
  bad format typed errors, plan assembly.
- Generated dual-engine contract suite.
- Playground `imageManipulatorInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy stub behavior 1:1; legacy
`.h/.m` deleted. Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs and were unchanged.
