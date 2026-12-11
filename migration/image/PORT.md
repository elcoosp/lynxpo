# image W2 port brief

## Legacy surface

- `packages/modules/image/types/index.d.ts`: `getCacheSize(): number`,
  `clearCache(): void`, `prefetch(url): boolean`,
  `isImageLoading(uri): boolean`, `cancelLoading(uri): void`.
- `ios/src/image.m` and `android/.../Image.java`: pure stubs — every
  method is a no-op returning `0`/`false`. There is no load behavior to
  port; the method surface is Expo's `expo-image` contract.

## Target

- Spec: `packages/modules/image/spec/image.spec.ts` with
  `@native-package com.lynxpo.image` and `@native Image` (the legacy Lynx
  registration name is `Image`, not `ImageModule`).
- Core: `crates/strata-m-image` (std only). `ImageCache` owns prefetch
  state: `prefetch` starts a load for a non-empty, uncached, not-already-
  loading URI (`true`), `complete_prefetch(uri, bytes)` moves it into the
  cache, `cancel_loading` drops in-flight loads, `get_cache_size` sums
  cached bytes, `clear_cache` evicts entries. No panics.
- Package: `@strata/image` dual-engine exports; `src/generated/` kept for
  `check-codegen`; native integration and `com.strata.*` namespace cutover
  deferred. Actual image fetching stays in the native shims, which report
  completion back into the core.

## Acceptance

- Rust core tests: prefetch → loading → complete → cached-size lifecycle,
  duplicate/cached/empty prefetch rejection, cancel semantics,
  clear-cache eviction.
- Generated dual-engine contract suite.
- Playground `imageInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
