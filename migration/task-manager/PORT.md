# task-manager W3 port brief

## Legacy surface

- `packages/modules/task-manager/types/index.d.ts`:
  `isTaskRegistered(taskName): boolean`, `getRegisteredTasks(): any`,
  `unregisterTaskAsync(taskName): void`. Native registration name is
  `TaskManager`.
- Twins keep the background-task registry (WorkManager / BGTaskScheduler
  registrations); the legacy facade types `getRegisteredTasks` as
  `string[]` and keeps `unregisterTaskAsync` synchronous.

## Target

- Spec: `packages/modules/task-manager/spec/task-manager.spec.ts` with
  `@native-package com.lynxpo.taskmanager` and `@native TaskManager`;
  all `@sync` per facade evidence. No Rust core (Class B).
- Package: `@strata/task-manager` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (3 methods).
- Playground `taskManagerInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy stub behavior 1:1; legacy
`.h/.m` deleted. Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs and were unchanged.
