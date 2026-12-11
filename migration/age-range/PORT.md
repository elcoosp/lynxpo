# age-range M8 port brief

## Origin

New M8 module (no legacy twin). Surface follows Expo SDK's AgeRange
(docs fetched 2026-12-11): `requestAgeRangeAsync` (thresholds),
`requestAgeSignalsAccessAsync` (Android consent), eligibility and
regulatory-feature queries (iOS), significant-update acknowledgment,
and Android fake signals for tests.

## Target

- Spec: `packages/modules/age-range/spec/age-range.spec.ts`
  (`@native-package com.lynxpo.agerange`), Class A. Requests cross
  the bridge as JSON strings (house convention); eligibility/features
  return nullable results per the Expo contract (`null` = unknown).
- Core: `crates/strata-m-age-range` (serde_json + shared contacts
  snapshot): threshold validation (required threshold1, strictly
  increasing by ≥ 2 years, ≤ 120), response normalization + threshold
  checks, fake-signals conflict validation. Native OS flows land at
  integration time; generated bindings exist now.
- Package: `@strata/age-range` dual-engine exports.

## Acceptance

- Rust core tests: threshold spacing/range matrix, response parsing,
  `meets_threshold` unknown-in-range semantics, fake conflict.
- Generated dual-engine contract suite (6 methods).
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/
  check:codegen/check:types/check:prebuild/check:routes/check:go/doctor/biome.

## Addendum: authored Swift shim (M8 module, no legacy twin)

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) implementing the generated spec directly:
hardware-availability checks and granted/undetermined permission
snapshots for CoreMotion sensors with listener registration as a
safe no-op until the native event bridge lands; honest
unavailable answers where iOS exposes no API (light sensor, hinge,
age signals). Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android Kotlin twins and host
autolink wiring for the M8 set remain a follow-up (the host build
does not yet register these modules on either platform).

## Addendum: authored Kotlin shim (M8 module, no legacy twin)

Authored Kotlin shim (`android/.../<Module>.kt`,
`@LynxNativeModule` JS name preserved) implementing the generated
spec directly, mirroring the Swift shim: real sensor availability
checks (Android exposes TYPE_LIGHT, unlike iOS), permission
snapshots, MediaRecorder recording, NotificationManager scheduling
with AlarmManager triggers and a dynamically registered receiver,
honest unavailable answers where no Android API is linked.
Verified by the aggregate `pnpm check:native:android` compile.
Host registration (apps/go module wiring + iOS autolink) remains a
follow-up on both platforms.
