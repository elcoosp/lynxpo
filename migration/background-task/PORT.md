# background-task W3 port brief

## Legacy surface

- `packages/modules/background-task/types/index.d.ts`:
  `isAvailableAsync(): boolean`,
  `registerTaskAsync(taskName, options): boolean`,
  `unregisterTaskAsync(taskName): boolean`, `getStatus(): any`.
  Native registration name is `BackgroundTask`.
- Twins schedule one-off background tasks (BGTaskScheduler /
  WorkManager); the legacy facade keeps every method synchronous
  despite the `Async` names.

## Target

- Spec: `packages/modules/background-task/spec/background-task.spec.ts`
  with `@native-package com.lynxpo.backgroundtask` and
  `@native BackgroundTask`; all `@sync` per facade evidence.
  No Rust core (Class B).
- Package: `@strata/background-task` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (4 methods).
- Playground `backgroundTaskInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
