# link-preview W3 port brief

## Legacy surface

- `packages/modules/link-preview/types/index.d.ts`:
  `generateLinkPreviewAsync(url: string): any` — fetches link metadata.
- Twins perform the fetch natively; the legacy facade passes the
  Promise through. No playground showcase hook exists.

## Target

- Spec: `packages/modules/link-preview/spec/link-preview.spec.ts` with
  `@native-package com.lynxpo.linkpreview`; return resolves to
  `Promise<Record<string, unknown>>`. No Rust core (Class B).
- Package: `@strata/link-preview` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (1 method).
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy stub behavior 1:1; legacy
`.h/.m` deleted. Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs and were unchanged.
