# sqlite W2 port brief

## Legacy surface

- `packages/modules/sqlite/types/index.d.ts`: `openDatabase(name): void`,
  `execSync(query): any`, `getAllSync(query): any`.
- `packages/modules/sqlite/android/SqliteModule.kt`: Kotlin signatures return
  `List<Map<String, Any>>`.
- `packages/modules/sqlite/android/src/main/java/com/lynxpo/sqlite/SqliteModule.java`
  and `packages/modules/sqlite/ios/src/SqliteModule.m`: in-memory toy mirrors
  backed by `:memory:`/static rows.

## Target

- Spec: `packages/modules/sqlite/spec/sqlite.spec.ts` with
  `@native-package com.lynxpo.sqlite` and typed
  `Array<Record<string, unknown>>` rows.
- Core: `crates/strata-m-sqlite` on pinned `rusqlite` 0.32.1 (`bundled`).
  `Database::open`, `Database::exec`, `Database::query`; typed `Value` rows;
  no panics.
- Package: `@strata/sqlite` dual-engine exports; `src/generated/` kept for
  `check-codegen`; native integration and `com.strata.*` namespace cutover
  deferred.

## Acceptance

- Rust core tests: memory round-trip, file persistence, `SQLite format 3\0`
  header/page format, non-result statement typed error.
- Generated dual-engine contract suite.
- Playground `sqliteInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
