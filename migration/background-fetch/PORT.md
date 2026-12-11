# background-fetch W3 port brief

## Legacy surface

- `packages/modules/background-fetch/types/index.d.ts`: `getStatus(): any`,
  `registerTaskAsync(taskName): void`, `unregisterTaskAsync(taskName): void`.
  Native registration name is `BackgroundFetch`.
- Twins schedule periodic background work (BGTaskScheduler / JobScheduler);
  the legacy facade keeps all three synchronous.

## Target

- Spec: `packages/modules/background-fetch/spec/background-fetch.spec.ts`
  with `@native-package com.lynxpo.backgroundfetch` and
  `@native BackgroundFetch`; register/unregister stay `@sync` per facade
  (codemod Promise lift corrected) and carry the frozen-data-backed
  `@permission ios:UIBackgroundModes` annotation (Android implicit).
  No Rust core (Class B).
- Package: `@strata/background-fetch` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (3 methods).
- Playground `backgroundFetchInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy stub behavior 1:1; legacy
`.h/.m` deleted. Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs and were unchanged.
