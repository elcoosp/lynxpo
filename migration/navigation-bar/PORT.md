# navigation-bar W3 port brief

## Legacy surface

- `packages/modules/navigation-bar/types/index.d.ts`:
  `setBackgroundColor(color)`, `setButtonStyle(style)`,
  `setVisibility(visible)`, `getVisibility(): any`. Native
  registration name is `NavigationBar`.
- Twins style the system navigation bar (Android `Window` navigation
  bar / iOS bar appearance); the legacy facade types `getVisibility`
  as a record.

## Target

- Spec: `packages/modules/navigation-bar/spec/navigation-bar.spec.ts`
  with `@native-package com.lynxpo.navigationbar` and
  `@native NavigationBar`. No Rust core (Class B).
- Package: `@strata/navigation-bar` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (4 methods).
- Playground `navigationBarInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy stub behavior 1:1; legacy
`.h/.m` deleted. Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs and were unchanged.
