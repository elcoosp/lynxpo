# magnetometer M8 port brief

## Origin

New M8 module (no legacy twin). Surface follows Expo SDK's
Magnetometer (expo-sensors): availability, permissions, listeners;
measurements are `{x, y, z}` in microtesla.

## Target

- Spec: `packages/modules/magnetometer/spec/magnetometer.spec.ts`
  (`@native-package com.lynxpo.magnetometer`), Class A.
- Core: `crates/strata-m-magnetometer` (std + shared contacts
  snapshot): µT sanitization, Euclidean field strength, `atan2`
  heading in `[0, 360)`. Native shims land at integration time;
  generated bindings exist now.
- Package: `@strata/magnetometer` dual-engine exports.

## Acceptance

- Rust core tests: strength norm, heading quadrants, non-finite
  sanitization.
- Generated dual-engine contract suite (5 methods).
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/
  check:codegen/check:types/check:prebuild/check:routes/check:go/doctor/biome.
