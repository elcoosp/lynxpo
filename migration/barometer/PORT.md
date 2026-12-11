# barometer M8 port brief

## Origin

New M8 module (no legacy twin). Surface follows Expo SDK's Barometer
(expo-sensors, docs fetched 2026-12-11): availability, permission
get/request, listener registration; measurements
`{pressure (hPa), relativeAltitude? (m, iOS), timestamp (s)}`.

## Target

- Spec: `packages/modules/barometer/spec/barometer.spec.ts`
  (`@native-package com.lynxpo.barometer`), Class A.
- Core: `crates/strata-m-barometer` (std + shared contacts snapshot):
  iOS kPa→hPa normalization, hypsometric relative-altitude estimate,
  NaN sanitization. Native shims (CMAltimeter/TYPE_PRESSURE) are
  authored at native-integration time; generated bindings land now.
- Package: `@strata/barometer` dual-engine exports.

## Acceptance

- Rust core tests: unit conversion, altitude anchors (0 at reference,
  ~988 m at 900 hPa), invalid-input handling.
- Generated dual-engine contract suite (5 methods).
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/
  check:codegen/check:types/biome.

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
