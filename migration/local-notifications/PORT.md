# local-notifications M8 port brief

## Origin

New M8 module (no legacy twin). Scheduling half of Expo SDK's
expo-notifications (docs fetched 2026-12-11): schedule/cancel/list,
`getNextTriggerDateAsync`, badge get/set. Push tokens, channels, and
permission prompts remain with `@strata/notifications` + native
integration; foreground-presentation handlers and response listeners
are JS-side follow-ups.

## Target

- Spec: `packages/modules/local-notifications/spec/local-notifications.spec.ts`
  (`@native-package com.lynxpo.localnotifications`), Class A, with
  Android-only `@permission POST_NOTIFICATIONS` on scheduling (frozen
  data; iOS has no plist key for notifications).
- Core: `crates/strata-m-local-notifications` (serde_json + shared
  calendar/contacts): trigger parsing (enum strings + legacy bare
  `{seconds}`), next-fire computation in UTC ISO (time-interval,
  date, daily, weekly Expo weekday 1=Sunday, monthly/yearly with
  month-length clamping), scheduling registry, badge state.
  Documented simplification: UTC only — shims convert local
  wall-clock triggers before calling in.
- Package: `@strata/local-notifications` dual-engine exports.

## Acceptance

- Rust core tests: civil-date anchors, next-fire matrix (incl.
  monthly/yearly clamping, past-date none), trigger validation,
  registry lifecycle, badge semantics.
- Generated dual-engine contract suite (7 methods).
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
