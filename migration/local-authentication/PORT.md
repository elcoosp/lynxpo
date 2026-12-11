# local-authentication W3 port brief

## Legacy surface

- `packages/modules/local-authentication/types/index.d.ts`:
  sync `hasHardware(): boolean`, `isEnrolled(): boolean`,
  `getEnrolledLevel(): string | null`, `supportedAuthenticationTypes(): string | null`;
  async `hasHardwareAsync/isEnrolledAsync(): any`,
  `getEnrolledLevelAsync/supportedAuthenticationTypesAsync(): any`,
  `authenticateAsync(prompt, cb): void` (callback).
- iOS (`LocalAuthenticationModule.m`): `LAContext` policy evaluation
  (`canEvaluatePolicy`) for hardware/enrolled; `evaluatePolicy` with a
  reply block for `authenticateAsync`.
- Android (`LocalAuthenticationModule.java`): `BiometricManager` /
  `FingerprintManager` equivalents; `BiometricPrompt` for authenticate.
- The legacy facade wraps the async/callback forms into Promises
  (`Promise<string>` for level/types) and exposes the sync getters the
  playground uses.

## Target

- Spec: `packages/modules/local-authentication/spec/local-authentication.spec.ts`
  with `@native-package com.lynxpo.localauthentication`;
  `authenticateAsync` is `@thread main @async` with the biometrics
  `@permission` annotation from frozen `docs/permissions/` data
  (`USE_BIOMETRIC` / `NSFaceIDUsageDescription`). No Rust core (Class B).
- Package: `@strata/local-authentication` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite.
- Playground `localAuthenticationInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
