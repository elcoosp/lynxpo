# strata-router + strata-cli (M6) port brief

## Router (`crates/strata-router`)

Static file-based routing: an `app/` tree compiles to
`routes.manifest.json` + `routes.d.ts` (`strata:routes` module with
typed `navigate<Path>(path, params?)`). Conventions: `index` → directory
path, `[id]` → `:id` dynamic param, `[...rest]` → `*rest` catch-all
(`string[]`), `(group)` dirs contribute no segment, `_layout` records
a layout, duplicate page paths are a hard error. Output is sorted and
byte-idempotent; `check` mode diffs against the committed baseline
(`apps/router-example/`). There is deliberately no runtime resolver —
bundler plugins (rspeedy/Rolldown adapters) inject the runtime
`navigate` against the manifest at build time (follow-up JS work);
this crate owns the manifest + types contract they consume.

## CLI (`crates/strata-cli`, binary `strata`)

- `generate [--module] [--check]` — spec → golden fixtures via
  `strata-codegen` lib (same discovery/write semantics as
  `strata-codegen generate --all`).
- `migrate [--module] [--force]` — legacy lift via `strata-codemod`
  lib (writes spec + `migration/<m>/report.json`; existing specs are
  skipped unless `--force`).
- `prebuild [--check]` — delegates to `strata-prebuild`.
- `routes [--app] [--out] [--check]` — delegates to `strata-router`.
- `doctor` — pin/alignment checks (Lynx 4.2.x minor, TS `^6.0.3`,
  Nitro exact `0.37.2`) plus prebuild/routes baseline cleanliness.
- `go` — honest stub until M7.

## Acceptance

- Router unit tests: conventions (index/layout/groups/dynamic/
  catch-all), typed d.ts emission, duplicate/bad-segment errors,
  generate/check round-trip.
- CLI pin-check unit test; `strata generate --check`, `strata routes
  --check`, and `strata doctor` all green on this repo;
  `strata migrate` is a no-op (all specs exist).
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/
  check:codegen/check:prebuild/check:routes/check:types/check:glue/biome.
