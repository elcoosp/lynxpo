# location W3 port brief

## Legacy surface

- `packages/modules/location/types/index.d.ts`: `providerStatus(): any`,
  `permissionsAsync(): any`, `requestPermission(): void`,
  `currentPositionAsync(): any`.
- Android (`LocationModule.java`): provider status map
  `{locationServicesEnabled, gpsAvailable, networkAvailable, authorized}`;
  permission map `{status, granted, canAskAgain}` from
  `ACCESS_FINE_LOCATION`/`ACCESS_COARSE_LOCATION`; last-known position
  `{latitude, longitude, accuracy}` (zeros + accuracy `-1` when absent).
- iOS (`LocationModule.m`, CoreLocation): same three maps.

## Target

- Spec: `packages/modules/location/spec/location.spec.ts` with
  `@native-package com.lynxpo.location`; `@permission` annotations from
  frozen `docs/permissions/` data (foreground: `ACCESS_FINE_LOCATION` /
  `NSLocationWhenInUseUsageDescription`). No Rust core (Class B).
- Package: `@strata/location` dual-engine exports; `src/generated/`
  kept for `check-codegen`; native integration and `com.strata.*`
  namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite.
- Playground `locationInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
