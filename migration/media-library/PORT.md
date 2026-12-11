# media-library W2 port brief

## Legacy surface

- `packages/modules/media-library/types/index.d.ts`: `permissionsAsync(): any`,
  `requestPermission(): void`, `albumsAsync(): any`, `assetsAsync(): any`.
- iOS (`MediaLibraryModule.m`, Photos): permission ternary
  `{status, granted}` (authorized→granted, denied→denied, else
  undetermined); albums are `{title, assetCount}` per `PHAssetCollection`
  (real counts); assets `{totalCount, hasNextPage: false}`.
- Android (`MediaLibraryModule.java`, MediaStore): permission from
  `READ_MEDIA_IMAGES`/`READ_EXTERNAL_STORAGE`; albums are deduped bucket
  names with `assetCount: 0` (counts never queried — limitation);
  assets count from cursor, `hasNextPage: false`; both gated on permission.
- The legacy facade types `albumsAsync` as a record array.

## Target

- Spec: `packages/modules/media-library/spec/media-library.spec.ts` with
  `@native-package com.lynxpo.medialibrary`; returns resolve to
  `Promise<Record<...>>` / `Promise<Array<Record<...>>>` from the
  native + facade evidence.
- Core: `crates/strata-m-media-library` (std + shared
  `strata-m-contacts`). It owns Photos authorization mapping
  (raw values match CN: 3→granted, 2→denied, else undetermined),
  permission-gated album grouping (title-keyed, counts summed,
  first-seen order, missing title → `""`), and asset pagination
  (`paginate(total, offset, limit)` → `{totalCount, hasNextPage}`).
  Typed totals only — no panics. The Android `assetCount: 0` limitation
  is a shim gap, documented, not core behavior.
- Package: `@strata/media-library` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Rust core tests: PH authorization mapping, gated album grouping
  (dedupe/sum/order/defaults), pagination edges (offset beyond total,
  exact page tail).
- Generated dual-engine contract suite.
- Playground `mediaLibraryInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
