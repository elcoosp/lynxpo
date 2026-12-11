# crypto W2 port brief

## Legacy surface

- `packages/modules/crypto/types/index.d.ts`: `getRandomBytes(byteCount): string | null`,
  `randomUUID(): string | null`, `getRandomBytesAsync(byteCount): any`,
  `digestString(algorithm, data, encoding): string | null`,
  `digestStringAsync(algorithm, data, encoding): any`.
- `ios/src/CryptoModule.m`: CommonCrypto SHA1/SHA256/SHA384/SHA512/MD5,
  `SecRandomCopyBytes`, `NSUUID`; unknown algorithm or byteCount outside
  `1..=1024` returns `nil`; encoding other than `BASE64` defaults to hex.
- `android/.../CryptoModule.java`: JCA `MessageDigest` (algorithm names
  upper-cased, `SHA-256` style), `SecureRandom`, `UUID.randomUUID()`;
  same `null` contract and HEX default.

## Target

- Spec: `packages/modules/crypto/spec/crypto.spec.ts` with
  `@native-package com.lynxpo.crypto`; the two legacy `any` async returns
  resolve to `Promise<string | null>` from the native evidence above.
- Core: `crates/strata-m-crypto` on RustCrypto (`sha1`/`sha2`/`md-5` 0.10),
  `base64` 0.22, `rand` 0.8 (OsRng). `digest_string`, `random_bytes`,
  `random_uuid_v4`; typed `Error`, no panics. UUIDs are lowercase v4
  (Android/`UUID.randomUUID()` shape).
- Package: `@strata/crypto` dual-engine exports; `src/generated/` kept for
  `check-codegen`; native integration and `com.strata.*` namespace cutover
  deferred.

## Acceptance

- Rust core tests: known-answer vectors for MD5/SHA1/SHA256/SHA384/SHA512
  (hex + base64), case-insensitive algorithms, HEX default encoding,
  unsupported-algorithm and byte-count-range typed errors, UUID v4 shape.
- Generated dual-engine contract suite.
- Playground `cryptoInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
