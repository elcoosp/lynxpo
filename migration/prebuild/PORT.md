# strata-prebuild (M5) port brief

## Sources (no hardcoded permission data)

- Spec `@permission` annotations collected from every
  `packages/modules/*/spec.ir.json` (16 distinct annotations today:
  7 Android, 7 iOS incl. `UIBackgroundModes`).
- Android names validated against `docs/permissions/perms.json`
  `constantValue` entries (unknown → hard failure).
- iOS descriptions resolved from frozen docs only, in order:
  `perms-unified-id-map.md` table Notes column, then the following
  paragraph in `raw-perms-ios-doc.md`. `UIBackgroundModes` becomes
  `["fetch"]` when the frozen background-fetch row declares it.
  Nothing is invented: unresolvable keys fail generation.

## Outputs (`apps/prebuild/`, committed baseline)

- `ios/Info.plist` — plist-crate merge into any existing file
  (sorted canonical rebuild; unrelated keys preserved).
- `android/AndroidManifest.xml` — quick-xml-validated merge:
  existing `<uses-permission>` names parsed, missing ones inserted
  textually before `<application>`; comments/content preserved.
- `ios/Package.swift` — SPM-first skeleton (decision D-5 below);
  module list as traceability comment until M7 wires products.
- `android/settings.gradle.kts` — plugin/dependency repos + one
  `include(":modules:<name>")` per module.

## Gates

- `cargo run -p strata-prebuild -- check` (via `pnpm check:prebuild`):
  regenerate in memory and diff against the committed baseline.
- Unit tests: frozen validation failure, plist/manifest merge
  preservation + byte-idempotency, config target flags.

## Deferred

`strata.config.ts` valibot layer compiles down to the committed
`strata.config.json` machine layer; `cargo-ndk` orchestration and
`.so` size budgets/runbook land with the Go host (M7); call-site
scraping cross-check from the legacy android-permissions plugin is
not reimplemented here (manifest-driven injection supersedes it; the
scraping plugin remains in the playground for legacy hosts).
