# sensors W3 port brief

## Legacy surface

- `packages/modules/sensors/types/index.d.ts`: `getAccelerometer(): any`,
  `getGyroscope(): any`, `isAvailable(): boolean`,
  `getAccelerometerAsync(): Promise<any>`, `getGyroscopeAsync(): Promise<any>`,
  `isAvailableAsync(): Promise<boolean>`.
- Twins wrap CoreMotion (`CMMotionManager`) / `SensorManager`:
  readings are `{x, y, z}` records or null when unavailable/no sample.
- The legacy facade types sync getters as `SensorReading | null` and
  async getters as `Promise<SensorReading>`.

## Target

- Spec: `packages/modules/sensors/spec/sensors.spec.ts` with
  `@native-package com.lynxpo.sensors`; sync getters
  `Record<string, unknown> | null` (codemod-dropped nullable union
  restored), async getters `Promise<Record<string, unknown>>`.
  No Rust core (Class B), no permission annotations (motion sensors
  need none on either platform for these reads).
- Package: `@strata/sensors` dual-engine exports; `src/generated/` kept
  for `check-codegen`; native integration and `com.strata.*` namespace
  cutover deferred.

## Acceptance

- Generated dual-engine contract suite.
- Playground `sensorsInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
