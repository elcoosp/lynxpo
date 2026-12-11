# generated React hooks (M4 remainder) port brief

## Design

`strata-codegen` now emits `react/<module>.ts` per non-view spec: one
`use<Method>` hook per spec method delegating to `@strata/react`'s
`useResource`, importing the dual-engine instance by package name
(`@strata/<module>`) so build-time `exports` conditions pick the
engine — no runtime branching, matching the facade rule. Sync and
async methods share the hook shape (the resource helper wraps sync
returns). Files live in each module package under `react/` (published
via `files[]`), depend on `@strata/react` as peer (`0.1.0`) + workspace
dev dependency for typechecking, and are covered by:

- golden byte-comparison (`check:codegen`, 75 modules gain `react/`),
- per-module tsconfig `include: react` plus a `paths` self-mapping
  (`@strata/<m>` -> `./facade/lynx.ts`) so declaration emit resolves
  the self-import before `dist` exists,
- biome generated-code overrides (formatter off, like facade/).

Playground showcase hooks remain hand-written (they aggregate several
calls and expose actions); app code can now prefer the generated
single-method hooks from `@strata/<module>/react` subpath? — hooks are
imported via the package file path `@strata/<module>/react/<module>`
via the `./react` exports subpath
(`dist/react/index.{js,d.ts}`, built by a third rslib engine entry
per package; engine-agnostic since it imports the facade by package
name and lets the bundler conditions resolve it).

## Acceptance

- Codegen unit test asserts hook emission (imports, deps arrays).
- `pnpm typecheck` covers every generated hook file.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/
  check:codegen/check:types/check:prebuild/check:routes/check:go/doctor/biome.
