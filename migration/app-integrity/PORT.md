# app-integrity W3 port brief

## Legacy surface

- `packages/modules/app-integrity/types/index.d.ts`:
  `isAvailableAsync(): boolean`,
  `integrityTokenAsync(options: string, cb): void` (callback),
  `codeHashAsync(): any`. Native registration name is `AppIntegrity`.
- Twins wrap Play Integrity (Android) / App Attest (iOS). The legacy
  facade keeps `isAvailableAsync`/`codeHashAsync` synchronous and
  wraps the token callback into a Promise.

## Target

- Spec: `packages/modules/app-integrity/spec/app-integrity.spec.ts`
  with `@native-package com.lynxpo.appintegrity` and
  `@native AppIntegrity`; shapes per facade evidence. No Rust core
  (Class B).
- Package: `@strata/app-integrity` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (3 methods).
- Playground `app-integrityInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
