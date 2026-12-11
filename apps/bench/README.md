# Strata bench harness (M1)

`pnpm bench:baseline` regenerates `bench/baseline.json`.

The harness has two halves:

- **Rust/C-ABI:** delegates to `crates/strata-bench` for empty-call, 1 KiB
  string, and 1 MiB buffer timings.
- **Main-hop counter:** statically scans every `@thread js` method in
  `packages/**/spec/*.spec.ts`, finds its Swift/Kotlin implementation in the
  matching `packages/strata-nitro-*` package, and counts main-thread dispatch
  sites in the method body. The count is written to `main_hop`.

The M1 counter is source-level, because the `apps/go` dual-engine host (M7)
does not exist yet. The M7 runtime device counter replaces the `kind`
(`static-scan`) without changing the metric name or unit.
