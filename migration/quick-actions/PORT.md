# quick-actions W3 port brief

## Legacy surface

- `packages/modules/quick-actions/types/index.d.ts`:
  `getShortcutItemsAsync(): Promise<any>`,
  `setShortcutItemsAsync(items: any): Promise<void>`,
  `clearShortcutItemsAsync(): Promise<void>`,
  `initialActionAsync(): Promise<any>`.
- Twins manage home-screen shortcuts (UIApplicationShortcutItem /
  ShortcutManagerCompat): array-of-maps gets, void sets.
- No playground showcase hook exists (registry entry only).

## Target

- Spec: `packages/modules/quick-actions/spec/quick-actions.spec.ts`
  with `@native-package com.lynxpo.quickactions`; arrays resolve to
  `Array<Record<string, unknown>>`. No Rust core (Class B).
- Package: `@strata/quick-actions` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (4 methods).
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
