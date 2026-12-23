# AGENTS.md — Strata repo contract

This file is binding for every agent working in this repository. It is derived
from RFC-STRATA-002 (`docs/STRATA_PLAN.md`). If a milestone prompt conflicts
with this file, stop and record the conflict in `audit/DECISIONS.md`.

## Prime directives

1. **Evolve in place.** Use `git mv`; never rewrite history. Keep Changesets,
   oxlint/oxfmt, Turbo, the test suite and the playground alive.
2. **Zero hand-written C++/ObjC.** Shared logic is Rust. Swift/Kotlin is either
   generated glue or a thin OS-API shim. Nitrogen's generated C++ is a compiler
   artifact: committed, `@generated`-headered, never edited.
3. **One spec per capability → both official codegens → four native targets.**
4. **Zero accidental UI-thread cost, measured, not asserted.**
5. **Expo-scale coverage**, not just the current 66 modules.

## Invariants (enforced in review)

1. Zero hand-written C++/ObjC. Nitrogen/autolink outputs are generated artifacts:
   committed, `@generated`-headered, idempotency-gated, never edited.
2. Zero panics across FFI/NAPI/WASM: `catch_unwind` at every boundary; typed
   error mapping; no `.unwrap()`/`.expect()` outside `#[cfg(test)]`.
   Use `strata_ffi::guard` for boundary work.
3. Strict SI units in all Rust cores; durations are `std::time::Duration`, never
   bare floats.
4. Valibot validation at every TS config boundary; spanned Rust diagnostics in
   codegen (zero panic on bad input).
5. Zero hardcoded permission data: `docs/permissions/` + `@permission`
   annotations only.
6. No runtime engine branching in facades; no runtime route resolution. Engine
   choice is a build-time `exports` condition (`strata:lynx` / `strata:nitro`).
7. Platform honesty: iOS-only capabilities return typed `UnsupportedPlatform`
   on Android — never fake data.
8. Engine minor-alignment (4.3.0 rule) and TS `^6.0.3` pin; changes require a
   decision record in `audit/DECISIONS.md`.
9. Scoreboard never red on `main`: build/typecheck/tests/codegen/native counters
   are monotonically maintained through waves; no test deleted without a
   `migration/TESTMAP.md` row.
10. Milestone scope discipline: touch only listed paths; the milestone's
    Non-goals are enforceable review criteria.

## Repository layout (target)

```
spec/<module>.spec.ts            SSOT per module (authoring surface)
packages/modules/<name>/         module package (generated twins + core.rs/shim)
packages/playground/             playground + conformance registry
apps/go/                         Strata Go dual-engine host (from StrataHost)
crates/strata-codegen/           spec -> {lynx inputs, nitro specs, rust glue,
                                 swift/kt glue, facade, tests, demo}
crates/strata-codemod/           legacy types/+lynx.lib.json+facades -> specs
crates/strata-ffi/               shared C-ABI/JNI/NAPI scaffolding (this repo)
crates/strata-m-*/               per-module Class-A Rust cores
crates/strata-prebuild/          plist/xml/SPM/Gradle emission (M5)
crates/strata-router/            app/ -> manifest + .d.ts + bundler plugins (M6)
crates/strata-cli/               `strata` binary
audit/                           M0 ground truth (modules.json, ANSWERS.md, PINS.json)
```

## Commands

| Purpose                       | Command                                                                                                         |
| ----------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Baseline gate (order matters) | `pnpm build && pnpm typecheck && pnpm test && pnpm check:codegen`                                               |
| Format check                  | `pnpm lint && pnpm format:check`                                                                                |
| Rust local gate               | `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` |
| Rust cross-check              | `cargo check --workspace --target aarch64-apple-ios-sim` (etc.)                                                 |
| Module audit                  | `node scripts/audit.ts`                                                                                         |
| Regenerate bindings           | `node scripts/regen-bindings.mjs`                                                                               |

## Milestone prompt skeleton

```
MILESTONE: M<N> — <title>
READ FIRST: docs/STRATA_PLAN.md §5.M<N>, audit/ANSWERS.md, audit/PINS.json, AGENTS.md
SCOPE (allowed paths): <explicit list>
NON-GOALS: <from milestone>
TASKS: T<N>.1..k (verbatim from RFC)
LOCAL GATES (must pass before zip): <commands>
CI GATES (will run on PR): <gate IDs>
DELIVER: zip {changed files, migration reports, gate logs}; PR body per §9.3; ship.toml entry
CI FAILURES FROM LAST RUN: <paste block — empty on first run>
DECISIONS DUE: [D-x] — record outcome + evidence in audit/DECISIONS.md
```

## PR body template

`Summary` (milestone objective) · `Scoreboard` (five counters before/after) ·
`Gates` (local ✅ / CI pending IDs) · `Decisions` ([D-x] outcomes + citations) ·
`Risk deltas` · `Non-goals honored` (checklist) · `Next milestone unblocked: yes/no`.
