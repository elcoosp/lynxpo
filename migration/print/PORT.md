# print W3 port brief

## Legacy surface

- `packages/modules/print/types/index.d.ts`: `printAsync(uri): void`,
  `selectPrinter(): any`, `isAvailable(): boolean`. Native
  registration name is `Print`.
- Twins present the system print flow (UIPrintInteractionController /
  PrintManager); the legacy facade keeps `printAsync` a synchronous
  void command despite its name, and types `selectPrinter` as a record.

## Target

- Spec: `packages/modules/print/spec/print.spec.ts` with
  `@native-package com.lynxpo.print` and `@native Print`;
  `printAsync` `@thread main @sync` per facade evidence. No Rust core
  (Class B).
- Package: `@strata/print` dual-engine exports; `src/generated/` kept
  for `check-codegen`; native integration and `com.strata.*` namespace
  cutover deferred.

## Acceptance

- Generated dual-engine contract suite (3 methods).
- Playground `printInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy stub behavior 1:1; legacy
`.h/.m` deleted. Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs and were unchanged.
