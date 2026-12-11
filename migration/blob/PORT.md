# blob W2 port brief

## Legacy surface

- `packages/modules/blob/types/index.d.ts`: `create(payload, type): string | null`,
  `size(blobId): number`, `type(blobId): string`,
  `slice(blobId, start, end, contentType): string | null`,
  `bytes(blobId): string | null`, `text(blobId): string | null`,
  `arrayBuffer(blobId): string | null`.
- Both twins (`BlobModule.m`, `BlobModule.java`) keep a process-scoped
  `blobId → {bytes, type}` map with UUID ids; payloads are base64 across
  the bridge. `slice` clamps: `s < 0 → 0`, `e > len || e < 0 → len`,
  `s > e → s = e` (after truncating the JS doubles). Missing ids: size
  `0`, type `""`, bytes/text/slice `null`. Invalid base64 decodes to
  empty (Android catch → empty; iOS ignores unknown characters).
- The legacy JS facade also hand-writes a Web-standard `Blob` class on
  top of the native accessors; no playground showcase uses the module.

## Target

- Spec: `packages/modules/blob/spec/blob.spec.ts` with
  `@native-package com.lynxpo.blob`; signatures unchanged from legacy
  `types/`.
- Core: `crates/strata-m-blob` (`base64` 0.22 + shared
  `strata-m-crypto` UUID v4 ids). `BlobStore::{create, size, type, slice,
  bytes_base64, text, array_buffer_base64}`. Strict base64 decode:
  invalid input stores empty bytes (Android rule; iOS's ignore-unknown
  behavior is the documented divergence). `text` is strict UTF-8
  (`None` on invalid, the iOS rule). No panics.
- Package: `@strata/blob` dual-engine exports; `src/generated/` kept for
  `check-codegen`; native integration and `com.strata.*` namespace
  cutover deferred. The generated instance replaces the legacy
  hand-written JS `Blob` class.

## Acceptance

- Rust core tests: create/size/type round-trip, base64 bytes/arrayBuffer,
  text incl. invalid UTF-8 → `None`, slice clamping matrix, missing-id
  semantics, invalid-base64 → empty.
- Generated dual-engine contract suite.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
