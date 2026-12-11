# audio W3 port brief

## Legacy surface

- `packages/modules/audio/types/index.d.ts`: `getStatus(): any`,
  `play(): void`, `pause(): void`, `setVolume(volume): void`,
  `setIsLooping(looping): void`. The native registration name is
  `Audio` (not `AudioModule`).
- Twins wrap AVPlayer (iOS) / MediaPlayer (Android) for a single
  playback session; `getStatus` returns a status record (the legacy
  facade types it `Record<string, any>`).

## Target

- Spec: `packages/modules/audio/spec/audio.spec.ts` with
  `@native-package com.lynxpo.audio` and `@native Audio`. No Rust core
  (Class B), no `@permission` annotation (playback only).
- Package: `@strata/audio` dual-engine exports; `src/generated/` kept
  for `check-codegen`; native integration and `com.strata.*` namespace
  cutover deferred.

## Acceptance

- Generated dual-engine contract suite.
- Playground `audioInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
