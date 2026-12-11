# music-library W2 port brief

## Legacy surface

- `packages/modules/music-library/types/index.d.ts`: `getAlbums(): any`,
  `getSongs(albumId): any`, `requestPermissions(): any`, `getPermissions(): any`.
  (No upstream `expo-music-library` exists; this is a retained LynxPo
  original — see the legacy facade header.)
- iOS (`MusicLibrary.m`): `getAlbums`/`getSongs` return `[]`;
  permissions hardcoded `{undetermined, false}`.
- Android (`MusicLibrary.java`): `getAlbums` returns `[]`; `getSongs`
  ignores `albumId` and returns two hardcoded demo tracks
  (`{id, title, artist, duration}`); permissions use an internal flag.
- The legacy facade types both list methods as record arrays; the
  playground calls `getSongs('')`.

## Target

- Spec: `packages/modules/music-library/spec/music-library.spec.ts` with
  `@native-package com.lynxpo.musiclibrary` and `@native MusicLibrary`;
  returns resolve to typed arrays/records from facade + native evidence.
- Core: `crates/strata-m-music-library` (std + shared
  `strata-m-contacts`). It owns album/song record parsing (missing
  string fields → `""`, negative durations → `0`), per-album filtering
  (empty `albumId` returns all songs — matching the playground's
  `getSongs('')` and the Android demo behavior), and duration totals.
  No panics.
- Package: `@strata/music-library` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Rust core tests: parsing defaults, album filtering (empty → all,
  matching → subset, unknown → empty), duration totals incl. clamping.
- Generated dual-engine contract suite.
- Playground `musicLibraryInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
