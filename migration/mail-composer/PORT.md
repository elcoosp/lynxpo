# mail-composer W3 port brief

## Legacy surface

- `packages/modules/mail-composer/types/index.d.ts`:
  `isAvailable(): boolean`, `getClients(): any`,
  `isAvailableAsync(): Promise<boolean>`, `getClientsAsync(): Promise<any>`.
- Drift: `composeAsync(subject, body, recipients)` exists in both
  native twins (`MFMailComposeViewController` / `ACTION_SENDTO`), the
  legacy facade (Promise<void>), and the playground, but is absent
  from legacy `types/` (same class of drift as image-manipulator).
- The legacy facade types client lists as `string[]`.

## Target

- Spec: `packages/modules/mail-composer/spec/mail-composer.spec.ts`
  with `@native-package com.lynxpo.mailcomposer`; full intended
  surface incl. `composeAsync` (`@thread main @async`). No Rust core
  (Class B).
- Package: `@strata/mail-composer` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (5 methods).
- Playground `mailComposerInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
