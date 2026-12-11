# updates W3 port brief

## Legacy surface

- `packages/modules/updates/types/index.d.ts`:
  `getNativeStateAsync(): any`, `checkForUpdateAsync(): any`,
  `fetchUpdateAsync(): any`, `isUpdateAvailableAsync(): boolean`,
  `reloadAsync(): void`.
- Twins expose the Expo Updates-style OTA surface (native state,
  check/fetch update, reload). The legacy facade passes the async
  calls through as Promises. No playground showcase hook exists.

## Target

- Spec: `packages/modules/updates/spec/updates.spec.ts` with
  `@native-package com.lynxpo.updates`; returns resolve to records /
  boolean / void Promises per types + facade evidence. No Rust core
  (Class B).
- Package: `@strata/updates` dual-engine exports; `src/generated/`
  kept for `check-codegen`; native integration and `com.strata.*`
  namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (5 methods).
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.
