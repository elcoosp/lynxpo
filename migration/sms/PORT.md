# sms W3 port brief

## Legacy surface

- `packages/modules/sms/types/index.d.ts`: `isAvailable(): boolean`,
  `sendSMS(addresses: string[], message: string): void`. Native
  registration name is `Sms`.
- Twins present the system message composer (MFMessageComposeViewController
  / ACTION_SENDTO smsto:).

## Target

- Spec: `packages/modules/sms/spec/sms.spec.ts` with
  `@native-package com.lynxpo.sms` and `@native Sms`; `sendSMS` is
  `@thread main @sync` with the Android-only `@permission
  android:android.permission.SEND_SMS` annotation from frozen
  `docs/permissions/` data (iOS has no such key). No Rust core (Class B).
- Package: `@strata/sms` dual-engine exports; `src/generated/` kept
  for `check-codegen`; native integration and `com.strata.*` namespace
  cutover deferred.

## Acceptance

- Generated dual-engine contract suite (2 methods).
- Playground `smsInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy stub behavior 1:1; legacy
`.h/.m` deleted. Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs and were unchanged.
