# cellular W3 port brief

## Legacy surface

- `packages/modules/cellular/types/index.d.ts`: sync
  `getCellularGeneration(): number`, `getIsoCountryCode/getCarrierName/
  getMobileCountryCode/getMobileNetworkCode(): string | null`; async
  variants `any`.
- Twins wrap TelephonyManager (Android) / CoreTelephony (iOS). The
  legacy facade types async variants as `Promise<number>` (generation)
  and `Promise<string>` (the rest).

## Target

- Spec: `packages/modules/cellular/spec/cellular.spec.ts` with
  `@native-package com.lynxpo.cellular`; async returns per facade.
  No Rust core (Class B), no permission annotations (carrier info reads
  need none beyond platform defaults in the legacy twins).
- Package: `@strata/cellular` dual-engine exports; `src/generated/`
  kept for `check-codegen`; native integration and `com.strata.*`
  namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (10 methods).
- Playground `cellularInfo` consumes the facade.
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
