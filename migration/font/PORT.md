# font W3 port brief

## Legacy surface

- `packages/modules/font/types/index.d.ts`: `isLoaded(fontFamily): boolean`,
  `loadedFonts(): any`, `processFontFamily(fontFamily): string`,
  `loadAsync(fontFamily): void`.
- Twins wrap CTFontManager (iOS) / Typeface (Android). The legacy
  facade types `loadedFonts()` as `string[]` and keeps `loadAsync` a
  synchronous void command despite its name.

## Target

- Spec: `packages/modules/font/spec/font.spec.ts` with
  `@native-package com.lynxpo.font`; `loadedFonts()` resolves to
  `string[]`, `loadAsync` stays `@sync void` per the facade. No Rust
  core (Class B).
- Package: `@strata/font` dual-engine exports; `src/generated/` kept
  for `check-codegen`; native integration and `com.strata.*` namespace
  cutover deferred.

## Acceptance

- Generated dual-engine contract suite (4 methods).
- Playground `fontInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
