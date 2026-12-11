# brightness W3 port brief

## Legacy surface

- `packages/modules/brightness/types/index.d.ts`: sync getters
  (`getBrightness`/`getSystemBrightness`/`getSystemBrightnessMode` numbers,
  `isUsingSystemBrightness` boolean), async variants (`any`/`Promise<any>`),
  `setBrightnessAsync(value)`, `addListener`/`removeListeners`.
- Twins wrap `UIScreen.brightness` / `Settings.System.SCREEN_BRIGHTNESS*`.
- The legacy facade types the async brightness reads as `Promise<string>`
  (stringified values) — preserved in the spec.

## Target

- Spec: `packages/modules/brightness/spec/brightness.spec.ts` with
  `@native-package com.lynxpo.brightness`. No Rust core (Class B).
- Package: `@strata/brightness` dual-engine exports; `src/generated/`
  kept for `check-codegen`; native integration and `com.strata.*`
  namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (11 methods).
- Playground `brightnessInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
