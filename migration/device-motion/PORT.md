# device-motion M8 port brief

## Origin

New M8 module (no legacy twin). Surface follows Expo SDK's
DeviceMotion (expo-sensors): availability, permissions, listeners;
measurements carry acceleration (with/without gravity), rotation
rate, orientation quaternion, and update interval.

## Target

- Spec: `packages/modules/device-motion/spec/device-motion.spec.ts`
  (`@native-package com.lynxpo.devicemotion`), Class A.
- Core: `crates/strata-m-device-motion` (std + shared contacts
  snapshot): component sanitization, Euclidean magnitudes, unit
  quaternion normalization with identity fallback, pitch/roll from
  the gravity-inclusive vector. Native shims land at integration
  time; generated bindings exist now.
- Package: `@strata/device-motion` dual-engine exports.

## Acceptance

- Rust core tests: magnitudes, pitch/roll axis cases, quaternion
  normalization/fallback, sanitization.
- Generated dual-engine contract suite (5 methods).
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/
  check:codegen/check:types/check:prebuild/check:routes/check:go/doctor/biome.
