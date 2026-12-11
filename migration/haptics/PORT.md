# haptics W3 package cutover (M1 pilot)

## Legacy surface

- `packages/modules/haptics/types/index.d.ts`: numeric
  `impactAsync(style: number)`, `notificationAsync(type: number)`,
  `selectionAsync()` — superseded by the M1 pilot spec.

## Target

- The M1 pilot spec (`spec/haptics.spec.ts`, Class B, `@thread main`
  sync commands + `supportsHaptics` async) is the SSOT; this wave only
  cuts the package over to `@strata/haptics` dual-engine exports with
  generated artifacts. No playground hook calls native haptics (static
  showcase rows), so only the workspace dependency changes.
- Native integration and `com.strata.*` namespace cutover deferred
  (generated glue already emitted by the M1/M2 pipeline).

## Acceptance

- Generated dual-engine contract suite from the pilot spec.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
