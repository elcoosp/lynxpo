# receive-sharing W3 port brief

## Legacy surface

- `packages/modules/receive-sharing/types/index.d.ts`:
  `getInitialIntentAsync(): any`, `hasIntentAsync(): boolean`,
  `addListener(event): void`.
- Twins deliver shared intents (Android intent extras / iOS
  NSUserDefaults bridge): initial intent map, has-intent boolean,
  listener registration. The legacy facade passes the async-named
  calls through as Promises; `hasIntentAsync` stays a sync boolean.
- No playground showcase hook exists.

## Target

- Spec: `packages/modules/receive-sharing/spec/receive-sharing.spec.ts`
  with `@native-package com.lynxpo.receivesharing`; shapes per facade
  evidence above. No Rust core (Class B).
- Package: `@strata/receive-sharing` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (3 methods).
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy stub behavior 1:1; legacy
`.h/.m` deleted. Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs and were unchanged.
