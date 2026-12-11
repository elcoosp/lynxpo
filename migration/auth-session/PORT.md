# auth-session W3 port brief

## Legacy surface

- `packages/modules/auth-session/types/index.d.ts`:
  `isAvailableAsync(): boolean`, `redirectUriAsync(): string`,
  `providerInfoAsync(): any`. Native registration name is `AuthSession`.
- Twins expose the Expo AuthSession-style redirect surface
  synchronously; the legacy facade keeps all three synchronous
  (`providerInfoAsync` as a record).

## Target

- Spec: `packages/modules/auth-session/spec/auth-session.spec.ts` with
  `@native-package com.lynxpo.authsession` and `@native AuthSession`;
  all `@sync` per facade evidence (codemod Promise lift corrected).
  No Rust core (Class B).
- Package: `@strata/auth-session` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (3 methods).
- Playground `auth-sessionInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
