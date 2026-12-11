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
