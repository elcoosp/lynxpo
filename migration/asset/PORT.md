# asset W3 port brief

## Legacy surface

- `packages/modules/asset/types/index.d.ts`: `isAvailableAsync(): boolean`,
  `assetInfoAsync(uri): any`, `localUriAsync(uri): string`. Native
  registration name is `Asset`.
- Twins resolve asset URIs to local files synchronously (boolean /
  info map / `file://` uri or `""`); the legacy facade keeps all three
  synchronous despite the `Async` names.

## Target

- Spec: `packages/modules/asset/spec/asset.spec.ts` with
  `@native-package com.lynxpo.asset` and `@native Asset`; all methods
  `@sync` per facade evidence (codemod Promise lift corrected).
  No Rust core (Class B).
- Package: `@strata/asset` dual-engine exports; `src/generated/` kept
  for `check-codegen`; native integration and `com.strata.*` namespace
  cutover deferred.

## Acceptance

- Generated dual-engine contract suite (3 methods).
- Playground `assetInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
