# network-addons W3 port brief

## Legacy surface

- `packages/modules/network-addons/types/index.d.ts`:
  `isAvailableAsync(): boolean`, `certificateInfoAsync(host): any`,
  `addInterceptorAsync(name): boolean`. Native registration name is
  `NetworkAddons`.
- Twins expose TLS/network instrumentation synchronously; the legacy
  facade keeps all three synchronous despite the `Async` names.

## Target

- Spec: `packages/modules/network-addons/spec/network-addons.spec.ts`
  with `@native-package com.lynxpo.networkaddons` and
  `@native NetworkAddons`; all `@sync` per facade evidence.
  No Rust core (Class B).
- Package: `@strata/network-addons` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (3 methods).
- Playground `network-addonsInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
