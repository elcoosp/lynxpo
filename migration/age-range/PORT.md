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
