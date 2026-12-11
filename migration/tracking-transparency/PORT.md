# tracking-transparency W3 port brief

## Legacy surface

- `packages/modules/tracking-transparency/types/index.d.ts`:
  `getAuthorizationStatus(): string`, `requestAuthorization(): string`.
  Native registration name is `TrackingTransparency`.
- Twins report/request App Tracking Transparency authorization
  synchronously (string status); the legacy facade keeps both sync.

## Target

- Spec: `packages/modules/tracking-transparency/spec/tracking-transparency.spec.ts`
  with `@native-package com.lynxpo.trackingtransparency` and
  `@native TrackingTransparency`; `requestAuthorization` carries the
  frozen-data `@permission ios:NSUserTrackingUsageDescription`
  annotation (raw iOS perms doc). No Rust core (Class B).
- Package: `@strata/tracking-transparency` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (2 methods).
- Playground `trackingTransparencyInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
