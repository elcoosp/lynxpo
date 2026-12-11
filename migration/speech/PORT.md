# speech W3 port brief

## Legacy surface

- `packages/modules/speech/types/index.d.ts`: `isSpeaking(): boolean`,
  `supported(): boolean`, `voices(): any`.
- iOS/Android twins wrap `AVSpeechSynthesizer` / `android.speech.tts`
  for the read-only status surface (`speak` itself is not exposed).
  `voices()` returns voice records; the legacy facade types them as
  `Record<string, string>[]`.

## Target

- Spec: `packages/modules/speech/spec/speech.spec.ts` with
  `@native-package com.lynxpo.speech`; `voices()` resolves to
  `Array<Record<string, unknown>>`. No `@permission` annotation:
  playback-only, no recording. No Rust core (Class B).
- Package: `@strata/speech` dual-engine exports; `src/generated/` kept
  for `check-codegen`; native integration and `com.strata.*` namespace
  cutover deferred.

## Acceptance

- Generated dual-engine contract suite.
- Playground `speechInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
