# constants W3 port brief

## Legacy surface

- `packages/modules/constants/types/index.d.ts`: `appOwnership()`,
  `platform()`, `executionEnvironment()`, `sessionId()`,
  `installationId()` (strings), `isHeadless()` (boolean),
  `systemFonts(): any`, `version(): any`.
- Twins expose Expo-Constants-style environment values; the legacy
  facade types `systemFonts()` as `string[]` and `version()` as a
  string record.

## Target

- Spec: `packages/modules/constants/spec/constants.spec.ts` with
  `@native-package com.lynxpo.constants`; `systemFonts()` resolves to
  `string[]`. No Rust core (Class B).
- Package: `@strata/constants` dual-engine exports; `src/generated/`
  kept for `check-codegen`; native integration and `com.strata.*`
  namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (8 methods).
- Playground `constantsInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

The legacy ObjC twin was replaced by an authored Swift shim
(`ios/src/<Module>.swift`, `@objc(<Module>)` registration name,
generated-spec conforming) implementing the same logic 1:1
(device: utsname/build info; network: getifaddrs + reachability;
cellular: honest unknown values without CoreTelephony; constants:
environment values). Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs (device was already Kotlin) and were
left unchanged; aggregate `check:native:android` stays green.
