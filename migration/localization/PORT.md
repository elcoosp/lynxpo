# localization W3 port brief

## Legacy surface

- `packages/modules/localization/types/index.d.ts`: `getLocales(): any`,
  `getCalendars(): any`.
- Twins wrap `Locale.getAvailableLocales()` / `NSLocale` equivalents;
  the legacy facade types both as record arrays.

## Target

- Spec: `packages/modules/localization/spec/localization.spec.ts` with
  `@native-package com.lynxpo.localization`; returns resolve to
  `Array<Record<string, unknown>>`. No Rust core (Class B).
- Package: `@strata/localization` dual-engine exports; `src/generated/`
  kept for `check-codegen`; native integration and `com.strata.*`
  namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (2 methods).
- Playground `localizationInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
