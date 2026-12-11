# contacts W2 port brief

## Legacy surface

- `packages/modules/contacts/types/index.d.ts`: `permissionsAsync(): any`,
  `requestPermission(): void`, `contactCount(): number`,
  `containerCount(): number`.
- `ios/src/ContactsModule.m`: `CNContactStore` authorization status mapped
  to `{status: "granted"|"denied"|"undetermined", granted}` (restricted and
  not-determined both read as `undetermined`); counts enumerate
  `CNContact`/`CNContainer` records and stay `0` when enumeration fails.
- `android/.../ContactsModule.java`: `READ_CONTACTS` self-permission mapped
  to `{status: "granted"|"undetermined", granted}` (no `denied` state);
  counts query `ContactsContract` cursors and return `0` without permission.

## Target

- Spec: `packages/modules/contacts/spec/contacts.spec.ts` with
  `@native-package com.lynxpo.contacts`; the legacy `any` permission return
  resolves to `Promise<Record<string, unknown>>` from the native evidence
  above (`{status, granted}` on both platforms).
- Core: `crates/strata-m-contacts` (no external crates). It owns
  permission-status normalization (`PermissionStatus::from_ios_authorization`
  / `from_android_permission` / `parse`), the permission snapshot record,
  and record counting (`parse_contact_ids`/`parse_container_ids` dedupe +
  drop empty identifiers; counts are `0` unless granted). No panics.
- Package: `@strata/contacts` dual-engine exports; `src/generated/` kept for
  `check-codegen`; native integration and `com.strata.*` namespace cutover
  deferred. `requestPermission` stays a pure OS shim (system dialog).

## Acceptance

- Rust core tests: iOS authorization mapping (including restricted/unknown
  → `undetermined`), Android boolean mapping, status string round-trip,
  snapshot record shape, gated counts, identifier dedupe/filtering.
- Generated dual-engine contract suite.
- Playground `contactsInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
