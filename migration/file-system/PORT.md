# file-system W2 port brief

## Legacy surface

- `packages/modules/file-system/types/index.d.ts`: `writeAsStringAsync(path, contents): any`,
  `readAsStringAsync(path): any`, `getInfoAsync(path): any`,
  `makeDirectoryAsync(path): any`, `deleteAsync(path): any`.
- Path rules (both twins): empty path rejected; exactly one leading `/`
  stripped; any `..` substring rejected; resolution is relative to the
  sandbox root (iOS `NSDocumentDirectory`, Android `Context.getFilesDir()`).
- `ios/src/FileSystemModule.m`: writes UTF-8 atomically and creates parent
  directories; read requires an existing file; info reports
  `{exists, isDirectory, size, uri}` (size `0` when missing, `file://` uri);
  mkdir returns a bool; delete returns bool, `nil` when missing.
- `android/.../FileSystemModule.java`: same sandbox rules via `File`;
  mkdir/delete return `null`; failures throw (iOS resolves `nil` — the
  facade types are the shared contract: see `src/index.ts`).

## Target

- Spec: `packages/modules/file-system/spec/file-system.spec.ts` with
  `@native-package com.lynxpo.filesystem`; the five legacy `any` returns
  resolve to `Promise<void>` / `Promise<string>` /
  `Promise<Record<string, unknown>>` / `Promise<boolean>` /
  `Promise<boolean | null>` from the native + legacy-facade evidence.
- Core: `crates/strata-m-file-system` (std only). `FileSystem::new(root)`
  - `resolve`, `write_as_string`, `read_as_string`, `get_info`,
    `make_directory`, `delete`; typed `Error` (`EmptyPath`,
    `EscapesSandbox`, `Io`), no panics. Deliberate divergences from the
    twins, documented: strict UTF-8 decoding (Android lossy-replaces),
    `size` is `0` for directories (iOS reports directory byte size),
    non-atomic writes (iOS `atomically:YES`), `file://` uri built from the
    supplied absolute root.
- Package: `@strata/file-system` dual-engine exports; `src/generated/`
  kept for `check-codegen`; native integration and `com.strata.*`
  namespace cutover deferred.

## Acceptance

- Rust core tests: sandbox resolution (empty/traversal/substring `..`),
  nested write→read round-trip with Unicode, missing/dir read errors,
  info for file/dir/missing, mkdir nesting, recursive delete, missing
  delete → `None`.
- Generated dual-engine contract suite.
- Playground `fileSystemInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
