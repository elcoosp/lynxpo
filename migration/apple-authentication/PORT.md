# apple-authentication W4 port brief

## Legacy surface

- `packages/modules/apple-authentication/types/index.d.ts`:
  `isAvailableAsync(): boolean`,
  `credentialAsync(options, cb): void`, `credentialStateAsync(user, cb): void`
  (callback convention). Native registration name is `AppleAuthentication`.
- iOS twin wraps `ASAuthorizationAppleIDProvider`; Android twin is a
  stub reporting unavailable. The legacy facade keeps availability
  synchronous and wraps both callbacks into Promises.

## Target

- Spec: `packages/modules/apple-authentication/spec/apple-authentication.spec.ts`
  with `@native-package com.lynxpo.appleauthentication` and
  `@native AppleAuthentication`; shapes per facade evidence.
  No Rust core (Class B).
- Package: `@strata/apple-authentication` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred. Android remains an
  honest unavailable stub until native integration.

## Acceptance

- Generated dual-engine contract suite (3 methods).
- Playground `apple-authenticationInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
