# health W2 port brief

## Legacy surface

- `packages/modules/health/types/index.d.ts`: `isAvailableAsync(): boolean`,
  `permissionsAsync(): any`, `requestPermissionsAsync(permissions: string): any`,
  `recordsAsync(options: string): any`, `writeRecordsAsync(records: string): any`.
  (No upstream `expo-health` exists; retained LynxPo original.)
- iOS (`health.m`): `isAvailableAsync` → `NO` (HealthKit unavailable in
  the simulator showcase); everything else returns `{}` / `[]` stubs.
- Android (`Health.java`): availability `true`; permissions/request/
  records/write all return `{available: true, status: "granted"}` maps
  (arguments ignored).
- The legacy facade (`src/index.ts`) types every non-boolean return as a
  Record; the playground sends `JSON.stringify(['Steps','HeartRate'])`
  for requests and `JSON.stringify({type: 'Steps'})` for record queries.

## Target

- Spec: `packages/modules/health/spec/health.spec.ts` with
  `@native-package com.lynxpo.health` and `@native Health`; all methods
  `@async`, returns per the legacy facade (codemod `void` fallback for
  `writeRecordsAsync` corrected; the iOS bare-array `recordsAsync` stub
  is a documented divergence from the Record contract).
- Core: `crates/strata-m-health` (`serde_json` 1.x + shared
  `strata-m-contacts`/`strata-m-calendar`). It owns availability
  passthrough of the platform truth, permission snapshots
  (`{available, status, granted}`), permission-request parsing (JSON
  string array, comma fallback), record query parsing
  (`{type, startDate, endDate, limit}`), record filtering (kind +
  lexicographic ISO overlap + limit), and write-record validation
  (kind/dates via the shared range check, finite values). Typed
  `Error`, no panics.
- Package: `@strata/health` dual-engine exports; `src/generated/` kept
  for `check-codegen`; native integration and `com.strata.*` namespace
  cutover deferred.

## Acceptance

- Rust core tests: availability passthrough, snapshot fields,
  permission-request parsing (JSON array, comma list, dedupe, empty and
  wrong-type errors), query parsing, record validation errors,
  filtering by kind/range/limit.
- Generated dual-engine contract suite.
- Playground `healthInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
