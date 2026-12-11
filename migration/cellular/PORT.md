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
