# Strata Go shell baseline (M7 seed) port brief

## Legacy surface

- `packages/playground/src/host/` — `LynxpoHost` ObjC Lynx shell
  (xcworkspace, 13 custom views, `host:ios` xcodebuild flow,
  `?fullscreen=true&enable_napi_addon=true` runtime semantics).
- `apps/nitro-host/` — RN/Nitro smoke host (`host:nitro:*` scripts
  via `scripts/host-nitro.mjs`).

## Target

- `strata go init` (in `strata-cli`) generates the Go shell baseline
  into `apps/go/`: `go.manifest.json` (engine pins from
  `audit/PINS.json` + 66 modules + 13 views), merged `ios/Info.plist`
  and `android/AndroidManifest.xml` (prebuild permission pipeline:
  frozen-data validated, idempotent), `ios/Package.swift` (SPM-first
  per D-5), `android/settings.gradle.kts`. Generation is additive —
  handwritten host sources in `apps/go/` are never overwritten.
- `strata go --check` drift-gates the baseline; `strata doctor`
  gained a sixth check (`go:baseline`).
- `apps/go/README.md` documents layout, engine flows, and honest
  status. Full Xcode/Gradle projects, CI release artifacts,
  dev-server QR for both engines, in-app bench harness, and FFI
  panic telemetry remain M7 integration steps (legacy shells stay
  runnable via `host:ios` / `host:nitro:*` meanwhile).

## Acceptance

- `strata go` + `strata go --check` green on this repo; unit test
  covers plan rendering from a hermetic fixture root.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/
  check:codegen/check:prebuild/check:routes/check:go/doctor/
  check:types/check:glue/biome.
