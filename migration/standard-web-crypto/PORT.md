# standard-web-crypto W2 port brief

## Legacy surface

- `packages/modules/standard-web-crypto/types/index.d.ts`:
  `isAvailableAsync(): boolean`, `randomBytesAsync(length: string): string`,
  `digestAsync(algorithm, data): string`.
- iOS (`StandardWebCrypto.m`): availability `YES`; random bytes parse the
  length string with `integerValue`, `<= 0` → `""`, else lowercase hex of
  `SecRandomCopyBytes` (unbounded, stack-allocated); digest resolves by
  substring (`SHA-1`/`SHA1`, `SHA-384`, `SHA-512`, `MD5`, else SHA-256)
  and hex-encodes (empty-string data still digests on iOS).
- Android (`StandardWebCrypto.java` + `.kt`): same surface via
  `SecureRandom`/`MessageDigest`; non-numeric or `<= 0` length → `""`;
  empty data → `""`; unknown algorithms fall back to `SHA-256`.

## Target

- Spec: `packages/modules/standard-web-crypto/spec/standard-web-crypto.spec.ts`
  with `@native-package com.lynxpo.standardwebcrypto` and
  `@native StandardWebCrypto`; all three methods `@async` per naming +
  legacy facade types.
- Core: `crates/strata-m-standard-web-crypto` over the shared
  `strata-m-crypto` core. It owns WebCrypto-name resolution
  (contains-match with SHA-256 default, `SHA1` exact alias),
  string-length parsing (trim + strict integer, unparsable/`<=0` → `""`),
  hex encoding, and a safety cap of 1024 bytes (documented divergence
  from the unbounded legacy twins, matching `@strata/crypto`). Empty
  data → `""` follows the Android twins (iOS digests the empty string).
- Package: `@strata/standard-web-crypto` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Rust core tests: algorithm resolution incl. default, digest known
  answers via the shared core, empty-data rule, length parsing
  (`"16"`, `" 16 "`, `"abc"`, `"0"`, `"-3"`, cap), hex shape.
- Generated dual-engine contract suite.
- Playground `standard-web-cryptoInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
