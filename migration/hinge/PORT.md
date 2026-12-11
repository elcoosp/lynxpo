# hinge M8 port brief

## Origin

New M8 module (no legacy twin). Surface follows Expo SDK's Hinge
(docs fetched 2026-12-11): synchronous `getHinge()` / `isAvailable()`
plus change listeners; hinge is `null` when unavailable or the device
has no hinge. Android never reports `closed` (angle near 0 is the
signal); iOS via `UIHingeInteraction`.

## Target

- Spec: `packages/modules/hinge/spec/hinge.spec.ts`
  (`@native-package com.lynxpo.hinge`), Class A.
- Core: `crates/strata-m-hinge` (std + shared contacts snapshot):
  angle sanitization/clamping `[0, 180]`, status parsing, Android
  `closed`→`unknown` coercion, angle-derived status thresholds
  (≤1° / ≥179°), `looks_closed` predicate. Native shims land at
  integration time; generated bindings exist now.
- Package: `@strata/hinge` dual-engine exports.

## Acceptance

- Rust core tests: reported-vs-derived status, Android coercion,
  threshold edges, sanitization, status round-trips.
- Generated dual-engine contract suite (4 methods).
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
