# document-picker W3 port brief

## Legacy surface

- `packages/modules/document-picker/types/index.d.ts`:
  `documentAsync(options: string): any`, `isAvailableAsync(): boolean`.
  Native registration name is `DocumentPicker`.
- Twins present the system document picker (UIDocumentPickerViewController
  / ACTION_OPEN_DOCUMENT) synchronously per the legacy facade; system
  pickers need no runtime permission.

## Target

- Spec: `packages/modules/document-picker/spec/document-picker.spec.ts`
  with `@native-package com.lynxpo.documentpicker` and
  `@native DocumentPicker`; `documentAsync` is `@thread main @sync`
  per facade evidence. No Rust core (Class B), no `@permission`.
- Package: `@strata/document-picker` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite (2 methods).
- Playground `documentPickerInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy stub behavior 1:1; legacy
`.h/.m` deleted. Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs and were unchanged.
