# pedometer M8 port brief

## Origin

New M8 module (no legacy twin). Surface follows Expo SDK's Pedometer
(expo-sensors, docs fetched 2026-12-11): availability, step count over
a date range, permissions get/request, step-count watch listeners.
`watchStepCount(callback)` becomes the house `addListener(eventName)`
pattern (same as brightness/screen-orientation). Dates travel as ISO
strings (no Date type in the spec grammar).

## Target

- Spec: `packages/modules/pedometer/spec/pedometer.spec.ts`
  (`@native-package com.lynxpo.pedometer`), Class A, with Android-only
  `@permission android:android.permission.ACTIVITY_RECOGNITION`
  annotations from frozen `docs/permissions/` data.
- Core: `crates/strata-m-pedometer` (std + shared calendar/contacts):
  step-session aggregation over inclusive ISO ranges (shared range
  validation), stride-based distance estimation with documented
  defaults/clamps. Native shims (CMPedometer / step-counter sensor)
  land at integration time; generated bindings exist now.
- Package: `@strata/pedometer` dual-engine exports.

## Acceptance

- Rust core tests: range sums incl. inclusive edges, invalid-range
  errors, empty-timestamp dropping, distance defaults/clamps.
- Generated dual-engine contract suite (6 methods).
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/
  check:codegen/check:types/check:prebuild/check:routes/check:go/doctor/biome.
