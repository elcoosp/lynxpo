# sharing W3 port brief

## Legacy surface

- `packages/modules/sharing/types/index.d.ts`: `isAvailable(): boolean`,
  `shareAsync(url): void`. Native registration name is `Sharing`.
- Twins present the system share sheet (UIActivityViewController /
  ACTION_SEND) synchronously per the legacy facade.

## Target

- Spec: `packages/modules/sharing/spec/sharing.spec.ts` with
  `@native-package com.lynxpo.sharing` and `@native Sharing`;
  `shareAsync` stays `@sync` (main thread) per facade evidence.
  No Rust core (Class B).
- Package: `@strata/sharing` dual-engine exports; `src/generated/`
  kept for `check-codegen`; native integration and `com.strata.*`
  namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (2 methods).
- Playground `sharingInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.
