# light-sensor M8 port brief

## Origin

New M8 module (no legacy twin). Surface follows Expo SDK's
LightSensor (expo-sensors): availability, permissions, listeners;
measurements are lux readings.

## Target

- Spec: `packages/modules/light-sensor/spec/light-sensor.spec.ts`
  (`@native-package com.lynxpo.lightsensor`), Class A.
- Core: `crates/strata-m-light-sensor` (std + shared contacts
  snapshot): lux sanitization (negative/non-finite → 0) and documented
  brightness buckets (dark/dim/indoor/bright/direct-sunlight).
  Native shims land at integration time; generated bindings now.
- Package: `@strata/light-sensor` dual-engine exports.

## Acceptance

- Rust core tests: sanitization, bucket thresholds incl. edges.
- Generated dual-engine contract suite (5 methods).
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/
  check:codegen/check:types/check:prebuild/check:routes/check:go/doctor/biome.
