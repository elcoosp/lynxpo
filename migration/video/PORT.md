# video W3 port brief

## Legacy surface

- `packages/modules/video/types/index.d.ts`: `getStatus(): any`,
  `play()`, `pause()`, `setVolume(volume)`, `setMuted(muted)`.
  Native registration name is `Video`.
- Twins wrap a single AVPlayer/MediaPlayer session; the legacy facade
  types `getStatus` as a record and keeps the controls synchronous.

## Target

- Spec: `packages/modules/video/spec/video.spec.ts` with
  `@native-package com.lynxpo.video` and `@native Video`. No Rust core
  (Class B).
- Package: `@strata/video` dual-engine exports; `src/generated/` kept
  for `check-codegen`; native integration and `com.strata.*` namespace
  cutover deferred.

## Acceptance

- Generated dual-engine contract suite (5 methods).
- Playground `videoInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.
