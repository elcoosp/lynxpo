# video-thumbnails W3 port brief

## Legacy surface

- `packages/modules/video-thumbnails/types/index.d.ts`:
  `thumbnailAsync(source, options): any`, `isAvailableAsync(): boolean`.
  Native registration name is `VideoThumbnails`.
- Twins generate thumbnails (AVAssetImageGenerator /
  MediaMetadataRetriever) synchronously per the legacy facade, despite
  the `Async` names.

## Target

- Spec: `packages/modules/video-thumbnails/spec/video-thumbnails.spec.ts`
  with `@native-package com.lynxpo.videothumbnails` and
  `@native VideoThumbnails`; both `@sync` per facade evidence.
  No Rust core (Class B).
- Package: `@strata/video-thumbnails` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (2 methods).
- Playground `videoThumbnailsInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy stub behavior 1:1; legacy
`.h/.m` deleted. Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs and were unchanged.
