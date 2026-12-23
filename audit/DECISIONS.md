# Strata decision log

Recorded outcomes for RFC-STRATA-002 decision gates. Append-only.

## [D-0] npm scope + repo rename — RECORDED (M0)

- **Question:** is the target npm scope available, and what is the fallback?
- **Evidence:** npm registry probes on 2026-12-04: `@strata/*` → 404 (no packages
  published), `@stratajs/*` → 404, `@getstrata/core` → **3.8.0 (TAKEN)**.
- **Decision:** target **`@strata`**, fallback **`@stratajs`**. Never `@getstrata`.
- **Caveat:** registry 404 on plausible names is strong but not proof of scope
  ownership; re-verify with an actual `npm publish --dry-run`/scope claim before M8.
- **Repo rename:** `gh repo rename strata` is a **user action** (not performed by the
  agent). Tracked here per RFC §10.1. Until then history is preserved on
  `elcoosp/strata` and all work happens on branch `feat/strata`.

## [D-1] M0 exit — RECORDED (M0)

- **Question:** are all `[Q]` answered or explicitly BLOCKED-with-escalation?
- **Decision:** YES. All Q-L questions are answered from repo evidence; external
  questions are BLOCKED with a named follow-up file/URL and a pre-committed fallback:
  - Q-L1: answered — classic ObjC `LynxModule` (iOS) + Java `LynxContextModule` (Android);
    NAPI addon route exists in autolink-codegen 0.6 but is unused today.
  - Q-L3: partially answered; engine-source thread confirmation BLOCKED (non-blocking).
  - Q-L4: answered — `LYNX_LAZY_REGISTER_UI` (iOS) + `LynxEnv.addBehavior` (Android).
  - Q-N1/Q-N2: answered via pinned docs; ArrayBuffer API detail BLOCKED (non-blocking).
  - Q-N3/Q-U3/Q-U4: BLOCKED external; all block later milestones only.
  - Q-L2: BLOCKED to M1 spike S1; fallback F1 already viable.
  - Q-L5: answered — `tools.rspack` merges Rspack config incl. `resolve.conditionNames`.
  - Q-3: answered — Java is the Android runtime; `android/*.kt` are stale scaffolds.

## [D-2] Rust binding path (NAPI vs F1) — RECORDED (M1)

- **Question:** does the Rust core bind via the Lynx NAPI addon path or the F1 C-ABI
  + generated ObjC/Java shim path?
- **Evidence (autolink-codegen 0.6.0):**
  - The NAPI path (`types/napi-native-module.d.ts`) generates a **user-owned**
    `shared/nativeModule/<ModuleName>.cc` whose callback bodies are intentionally
    left for the library author → hand-written C++.
  - The platform path (`types/platform-native-module.d.ts`, or legacy
    `types/**/*.d.ts`) generates Swift/ObjC/Java + TS facades only.
  - `@lynx-js/primjs` NAPI subspec is pinned in the Podfile, so NAPI is technically
    available, but its ownership model conflicts with prime directive 2.
- **Decision:** **F1 wins.** The Lynx engine route uses generated ObjC/Java platform
  modules (`autolink-codegen`) whose implementations are generated shims onto the
  Rust C-ABI (`strata-ffi`). The Nitro route uses `nitrogen`-generated
  C++/Swift/Kotlin over the same Rust cores. The NAPI addon route is rejected for
  M1; **Q-L2 is off the critical path**.
- **Impact:** "zero hand-written C++/ObjC" stays enforceable on both engines.

## [D-3] Codegen type subset — RECORDED (M1)

- **Evidence (measured, not asserted):**
  - `@lynx-js/autolink-codegen@0.6.0` rejects string-literal unions in both platform
    and NAPI typings (`Unsupported type … supports N-API wrapped value types and
    unions with null`). It accepts primitives, arrays, typed arrays, `Record`/`Map`,
    `Promise<T>`, named object interfaces, and `T | null`.
  - `nitrogen@0.37.2` rejects **inline** unions (`Inline union types … are not
    supported`); a **named alias** (`export type X = 'a' | 'b'`) works and generates
    Swift `typealias` + Kotlin `enum class` + C++ `enum class`.
- **Decision:**
  - Authoring specs may use string-literal unions (they carry validation intent).
  - `strata-codegen` emits Lynx typings with literal unions **widened to `string`**
    (preserving `| null`), and emits Nitro specs with literal unions **hoisted to
    named aliases** (`<Module><Method><Param>`, e.g. `HapticsImpactStyle`).
  - Codegen validates the restricted subset with spanned diagnostics (no panics):
    no generics, no optional methods, static identifier keys, declared return
    types, `@thread` present, `@sync`/`@async` consistent with `Promise<T>`.
- **Verified end-to-end:** haptics + secure-store specs → `strata-codegen` →
  `lynx-autolink-codegen` (TS + iOS ObjC + Android Java) and `nitrogen@0.37.2`
  (shared C++ + Swift + Kotlin), both exit 0.

## [D-4] F1 C-ABI native proof — RECORDED (M1)

- **Question:** does the F1 path (Rust core → C-ABI → generated shims) actually
  link and run on both native target families?
- **Evidence (local macOS, 2026-12-04):**
  - Toolchain: Xcode 26.4 / iOS 26.4 simulator, CocoaPods 1.17.0,
    `cocoapods-lynx-library` 4.2.0, NDK 27.1.12297006, Java 21, Android
    `sdk_gphone64_arm64` emulator.
  - `cargo build -p strata-m-secure-store --release` succeeds for
    `aarch64-apple-ios-sim` and `aarch64-linux-android`.
  - A plain C harness linked against `libstrata_m_secure_store.a` and run via
    `xcrun simctl spawn` on iOS 26.4 and `adb shell` on the arm64 emulator both
    print `ALL PASS` (self-test, seal/open roundtrip, wrong-key rejection).
  - `pnpm check:native:android` → `BUILD SUCCESSFUL`;
    `pod install` (72 deps) + `pnpm check:native:ios` → `** BUILD SUCCEEDED **`
    and `verify-ios-build: StrataHost.app OK`.
- **Decision:** F1 is confirmed on both native families; the same C-ABI is what
  the generated ObjC/Java shims plus the nitrogen Swift/Kotlin wrappers call.
  Local native gates are reproducible on this Mac (no CI-only blocker remains
  for M1 evidence).



## [D-5] F1 shim proof: JNI + cbindgen/Swift glue — RECORDED (M1)

- **Question:** do generated/idiomatic native bindings over the C-ABI run, not
  just a raw C harness? Specifically Android JNI and iOS Swift via the cbindgen
  header/module map.
- **Evidence (local macOS, 2026-12-05):**
  - `src/jni_bridge.rs` (`cfg(target_os = "android")`) exports
    `Java_com_strata_securestore_SecureStoreBridge_{seal,open,selfTest}`; verified
    with `llvm-nm -D` on the `aarch64-linux-android` cdylib.
  - Java `SecureStoreBridge` + `Driver` compiled with `javac -source 8`, `d8
    --min-api 24`, run on the arm64 emulator via
    `CLASSPATH=… app_process /system/bin …` → `ALL PASS (jni)` (self-test,
    seal/open roundtrip, wrong-key rejection).
  - cbindgen 0.29.4 emits `include/strata_secure_store.h` + `module.modulemap`
    (`module StrataSecureStore`). A Swift harness `import StrataSecureStore`
    links the iOS-sim staticlib and runs via `xcrun simctl spawn` →
    `ALL PASS (swift)`.
  - Reproducible gate: `node scripts/check-native-rust.mjs [--ios|--android]`
    builds, compiles, boots (if needed), and runs both; `--ios`/`--android`
    select one. `jni` is an Android-only dependency (not built for iOS).
- **Decision:** the C-ABI is a stable seam for both generated ObjC/Java (Lynx
  route) and nitrogen Swift/Kotlin (Nitro route). Keep native smoke harnesses
  under `crates/strata-m-secure-store/native/`; promote the script to a gate once
  CI runners expose simulators/emulators (M1 G3 partial locally).

## [D-6] T1.2 facade dual-build + M1 integration target — RECORDED (M1)

- **Question:** how does one spec produce engine-selected facades without
  runtime branching, and where do generated artifacts live during M1?
- **Implemented:** `strata-codegen` now emits, per spec:
  - `facade/lynx.ts` — typed wrapper over `NativeModules.<Pascal>Module`
    (`export const <camel>: <Pascal>`); literal unions widen to `string`
    (Lynx codegen has no enums), `T | null` preserved.
  - `facade/nitro.ts` — `NitroModules.createHybridObject<<Pascal>Module>(
    '<Pascal>Module')` typed by the generated `*.nitro.ts`.
  - `facade/exports.json` — `exports["."]` keyed only by `strata:lynx` /
    `strata:nitro`; **no `default` condition**, so an unconfigured bundler fails
    loudly instead of silently picking an engine (invariant 6).
- **Evidence:** CLI emits all three for `haptics` + `secure-store`; a strict
  `tsc --noEmit` run (`strict`, `moduleResolution: Bundler`) against a stub
  `react-native-nitro-modules` declaration typechecks both modules' generated
  facades and Nitro specs (`TYPECHECK OK`).
- **Decision (integration target):** keep M1 generated facades as codegen
  output / spike fixtures. Do **not** overwrite the legacy
  `packages/modules/*/src/index.ts` surface (`setItemAsync`/`getItemAsync`/…)
  yet — that rename belongs to the M3 codemod + 843-test adaptation so the
  scoreboard stays green. M1 exit evidence uses the generated artifacts
  directly.

## [D-7] T1.7 bench baseline (Rust/C-ABI slice) — RECORDED (M1)

- **Harness:** `crates/strata-bench` (`cargo run -p strata-bench --release --
  --out bench/baseline.json`, aliased as `pnpm bench:baseline`). Warm-up then
  timed loop; `black_box` prevents elision. No `.unwrap()`/panics in the binary.
- **Metrics:** `empty_call` (FFI free of empty buffer), `ffi_self_test`,
  `string_1kb_{seal,open}`, `buffer_1mb_{seal,open}` (through the C-ABI, incl.
  buffer alloc/free), `core_{string_1kb,buffer_1mb}_seal` (direct Rust).
  `main_hop` is emitted as `null` until the JS/Nitro host exists (T1.5) — not
  faked.
- **Baseline:** committed `bench/baseline.json` (macOS arm64, router machine):
  empty 0.3 ns/op, self-test ~5.0 us, 1 KiB seal ~9.5 us, 1 MiB seal ~7.3 ms.
  Numbers are machine-specific; the golden is for **relative regression on the
  same runner**, not absolute claims. Engine/build metadata (`os`, `arch`) is in
  the file; no timestamp, so regeneration is diff-stable.
- **Decision:** Rust-side baseline is the M1 reference; JS↔native numbers and
  the main-hop counter are added when T1.5 host lands, under the same schema
  (`schema: 1`).

## [D-8] T1.2 generated haptics shims (Lynx route) — RECORDED (M1)

- **Emitter:** `strata-codegen` now emits, for the haptics spec only (template
  is per-module until M2 generalizes it):
  - `glue/ios/HapticsModule.h` — `@LynxNativeModule("HapticsModule")`,
    `@interface HapticsModule : NSObject <HapticsSpec>`.
  - `glue/ios/HapticsModule.m` — `methodLookup` + UIKit
    `UIImpactFeedbackGenerator` / `UINotificationFeedbackGenerator` /
    `UISelectionFeedbackGenerator` mapping from the spec's string unions.
  - `glue/android/com/strata/haptics/HapticsModule.java` — extends the official
    generated `HapticsSpec`, implements all abstract methods with
    `Vibrator`/`VibrationEffect`.
  Emitter refuses to fire unless the spec still has all four haptics methods, so
  a spec edit cannot silently leave a mismatched shim.
- **Facade fix:** Lynx facades now wrap `@async` methods in `Promise.resolve(...)`
  so the declared `Promise<T>` contract holds even though the Lynx codegen
  surface is synchronous.
- **Compile evidence:** `scripts/check-glue.mjs` (alias `pnpm check:glue`) runs
  spec → `strata-codegen` → official `lynx-autolink-codegen`, then:
  - `clang -fsyntax-only -fobjc-arc -target arm64-apple-ios15.0-simulator`
    against the iOS SDK + minimal `Lynx/LynxModule.h` stub → OK.
  - `javac -source 8 -target 8` against the generated `HapticsSpec.java`,
    Android platform jar, and minimal `LynxContextModule`/`LynxContext` stubs →
    OK (implements every abstract method).
- **Deferred:** secure-store glue (Keychain/Keystore shim) and Nitro
  Swift/Kotlin implementations (nitrogen protocol exists; they need the T1.5
  host for pods/Gradle registration) — recorded, not faked.

## [D-9] Nitro Swift/Kotlin haptics glue — RECORDED (M1)

- **Supersedes** the "[D-8] Deferred" note for Nitro glue; secure-store glue is
  still deferred.
- **Emitter:** haptics now also emits:
  - `glue/nitro/HybridHapticsModule.swift` — `final class ... :
    HybridHapticsModuleSpec`; UIKit generators for the two union params;
    `Promise.resolved(withResult: true)` for `supportsHaptics`.
  - `glue/nitro/HybridHapticsModule.kt` — `HybridHapticsModuleSpec` subclass;
    `Vibrator`/`VibrationEffect`; `Promise.resolved(true)`.
- **Compile evidence** (`pnpm check:glue`, all four shims):
  - Swift: build a `NitroModules` stub module (`HybridObject`, `Promise`), then
    `swiftc -typecheck -target arm64-apple-ios15.0-simulator` the stub
    protocol/enums + generated glue → OK.
  - Kotlin: `kotlinc -cp android-37.1/android.jar` against stub
    `HybridObject`/`Promise`/spec/enums + generated glue → OK (deprecation
    warnings for pre-API-26 vibrate only).
- **Honest limit:** stubs mirror nitrogen's generated shapes, so this proves the
  glue implements the contracts and uses the right platform APIs. Real
  linkage/registration (pods, Gradle, `NitroModules`) still lands with T1.5.

## [D-10] T1.2 generated secure-store shims (Lynx + Nitro) — RECORDED (M1)

- **Supersedes** the "[D-8]/[D-9] Deferred" note for secure-store glue.
- **Boundary split:** the Rust core (`strata-m-secure-store`) owns the AES-GCM
  envelope; generated OS shims own custody only. iOS uses the Keychain for both
  the 32-byte master key and sealed items (AAD = item key). Android wraps the
  master key with an Android Keystore AES-GCM key and stores sealed items in
  private `SharedPreferences`. Both call the existing boundary: C-ABI
  `strata_secure_store_{seal,open}` on iOS, JNI
  `SecureStoreBridge.{seal,open}` on Android.
- **Emitter:** `strata-codegen` now also emits, gated on all four secure-store
  methods:
  - `glue/ios/SecureStoreModule.h/.m`
  - `glue/android/com/strata/securestore/SecureStoreBridge.java` (JNI decls)
  - `glue/android/com/strata/securestore/SecureStoreStore.java` (Keystore +
    prefs custody, shared by the Lynx and Nitro shims)
  - `glue/android/com/strata/securestore/SecureStoreModule.java`
  - `glue/nitro/HybridSecureStoreModule.swift/.kt`
- **Compile evidence:** `pnpm check:glue` now generates both specs into separate
  roots (they share `types/index.d.ts` names) and compiles:
  - ObjC against the real cbindgen header/module map
    (`crates/strata-m-secure-store/include`) plus Security.framework → OK.
  - Swift `-typecheck` importing the real `StrataSecureStore` C module and a
    Nitro stub with `Variant_NullType_String`/`NullType` → OK.
  - `javac` the official `SecureStoreSpec` + all three generated Java shims →
    OK; `kotlinc` the Nitro shim against the compiled Java classes + android.jar
    → OK.
- **Why shared Java custody class:** avoids duplicated Keystore logic between
  the Lynx (`SecureStoreModule`) and Nitro (`HybridSecureStoreModule`) routes.
  JNI symbols force the `com.strata.securestore.SecureStoreBridge` name, so
  Kotlin delegates to the generated `SecureStoreStore` (public custody helper).
- **Honest limit:** compile/type proof only. Real Keychain/Keystore runtime
  linkage and host registration (pods/Gradle, T1.5) remain pending, as does an
  on-device secure-store round-trip test.


## [D-11] T1.5 Nitro host runtime proof (iOS + Android) — RECORDED (M1)

- **iOS:** build with the normal simulator ad-hoc identity (`Sign to Run
  Locally`, `CODE_SIGN_IDENTITY=-`), not `CODE_SIGNING_ALLOWED=NO`. Installing
  the linker-only unsigned app lets haptics boot but Keychain writes fail with
  `SecureStoreError.crypto`; ad-hoc signing fixes it. Boot probe calls
  `supportsHaptics`, secure-store `isAvailable`, `setItem`, `getItem`, and
  `deleteItem`, then fires selection/impact/notification haptics. Screenshot
  shows `boot: true`. Evidence: `/tmp/strata-ios.png`.
- **Android:** the emulator AVD `flux_arm` is `arm64-v8a`, so the proof build
  must target `arm64-v8a`, not only `x86_64`. Built
  `libstrata_m_secure_store.so` for `aarch64-linux-android` with NDK
  `27.1.12297006` and copied it to the package `jniLibs/arm64-v8a`; then
  `./gradlew :app:assembleDebug -PreactNativeArchitectures=arm64-v8a`.
  Installed/launched `com.nitrohost/.MainActivity`; screenshot shows
  `boot: true`. Evidence: `/tmp/strata-android.png`, `/tmp/strata-android.log`.
- **Nitro Android registration constraints found and fixed:**
  - Nitrogen's generated JNI descriptor hardcodes the implementation class to
    `com.margelo.nitro.<cxxNamespace>.Hybrid<Name>`. Generated Kotlin
    implementations must live in that package, not the human-facing
    `com.strata.*` package. Codegen was updated accordingly.
  - The module `.so` must export `JNI_OnLoad` and call the generated
    `registerAllNatives()`. Codegen now emits `glue/android/cpp-adapter.cpp`;
    the package CMake target compiles `android/src/main/cpp/cpp-adapter.cpp`.
  - The autolinked `ReactPackage` must call
    `System.loadLibrary("<androidCxxLibName>")` in `init` so `JNI_OnLoad` runs.
    The generated `*OnLoad.kt` is `internal` and is not callable from the
    package class; loading the library directly triggers registration.
  - JNI-facing Java custody helpers must be `public` (cross-package Kotlin
    callers), not package-private.
  - Android haptics needs `<uses-permission android:name="android.permission.VIBRATE" />`
    in the module manifest; without it `Vibrator.vibrate` throws from the Nitro
    call site. M2 permission generation should own this instead of a literal.
- **Reproduction:** `scripts/build-nitro-secure-store.sh` rebuilds the iOS
  universal archive and both Android ABIs. The binaries are ignored because
  the iOS archive is ~36 MB; run the script before building the host.
- **Honest limit:** haptic actuation itself was not physically observable on
  the headless emulator, but both module calls execute without errors and the
  secure-store round-trip returns `true`. Real device actuation remains
  device-verification.

## [D-12] T1.6 host wiring target (Nitro host seed) — RECORDED (M1)

- **Question:** the plan names `StrataHost` (iOS + Android) as the T1.6 target,
  but the repository only contains an iOS Lynx host; there is no Android
  `StrataHost` app.
- **Decision:** for M1, T1.6 is satisfied by the Nitro new-architecture host at
  `apps/nitro-host`, which already links both spike modules. Root commands
  `pnpm host:nitro:ios` and `pnpm host:nitro:android` build the Rust libraries,
  build a Release app with the JS bundle embedded (no Metro), install, and
  launch. Both were re-verified on 2026-12-07 against the iOS 26.4 simulator
  (`/tmp/strata-host-ios-release.png`) and the arm64 Android emulator
  (`/tmp/strata-host-android-release.png`); both show `boot: true`.
- **iOS:** Release avoids Metro and keeps the normal ad-hoc simulator identity
  required for Keychain writes. If `ios/.xcode.env.local` is stale (it is
  gitignored), update its `NODE_BINARY` to `command -v node`.
- **Android:** `apps/nitro-host/android/app/build.gradle` resolves
  `hermes-compiler` through `react-native` for Release JS bundling under pnpm's
  strict layout. Release uses the template debug keystore.
- **Deviation:** the iOS `StrataHost` remains on the legacy Lynx module set and
  was not replaced; the plan's Android `StrataHost` never existed in this repo.
  The M7 `apps/go` dual-engine host is the merge point for both engines.

## [D-13] T1.7 main-hop counter (`apps/bench`) — RECORDED (M1)

- **Question:** T1.7 requires an `apps/bench` harness and a main-hop counter,
  but no runtime device bench host exists in M1 (the M7 `apps/go` host is the
  later home for the live perf gate).
- **Decision:** `apps/bench` orchestrates the existing Rust/C-ABI bench and adds
  a static `@thread js` main-hop check. `pnpm bench:baseline` now runs it and
  passes the resulting count to `crates/strata-bench --main-hop`, so
  `bench/baseline.json` carries `main_hop: { unit: "hops", value: 0,
  kind: "static-scan" }`.
- **Check:** for each `@thread js` method in `packages/**/spec/*.spec.ts`, the
  matching `packages/strata-nitro-*` Swift/Kotlin implementation body is
  scanned for `DispatchQueue.main`, `.main.async/sync`, `MainScope`,
  `runOnUiThread`, `Looper.getMainLooper`, and `Dispatchers.Main`. A missing
  implementation fails the run; any dispatch site increments the counter.
- **Result:** 0 hops for haptics `supportsHaptics` and secure-store
  `setItem`/`getItem`/`deleteItem`/`isAvailable`.
- **Honest limit:** this is a source-level counter, not a runtime sample. It
  proves the generated shims contain no main-thread dispatch for `@thread js`;
  G9's runtime device counter lands with the M7 `apps/go` bench. The metric
  name/unit stay stable; only `kind` changes to `runtime-device` later.
- **Baseline:** regenerated on the router machine (macOS arm64) with the same
  schema and no timestamp.

## [D-14] M2 `strata-codegen` v1 compiler surface — RECORDED (M2)

- **Annotation grammar:** interface docs accept `@module`, `@platforms`,
  `@class`, `@view`, `@core`, `@permission`; method docs accept `@thread`,
  `@sync`, `@async`, `@hot`, `@permission`. Unknown or duplicate annotations
  are spanned diagnostics. `@permission` now collects every following value
  (`android:<permission.id>` / `ios:<Info.plist key>`) and rejects malformed
  entries.
- **Validation:** duplicate methods, view properties on non-`@class C` specs,
  invalid view element names, and unsupported view property types all return
  diagnostics instead of panicking. Parser syntax diagnostics now use the
  first oxc label span instead of `0:0`.
- **New generators:** per module, emit `contract/<module>.contract.test.ts`
  (one parity suite run against both facades with mocked natives),
  `demo/<module>.demo.ts`, `demo/registry-entry.json`, plus `spec.ir.json`.
  Class-C `@view` specs additionally emit Swift/Kotlin subclass skeletons and
  `view/registration.json` with Lynx + NitroUI keys.
- **CLI:** `generate <spec> --out <dir> [--check]`, `generate --all [--root]
  [--out] [--check]`, and `doctor [--root]`. `generate --all --check` compares
  against committed golden files and re-emits in memory to prove idempotency;
  `doctor` checks `audit/PINS.json`, `package.json` packageManager alignment,
  `Cargo.toml`, and every spec. The package script is `pnpm codegen:doctor`
  because pnpm reserves the bare `doctor` command for its built-in.
- **Gates:** `crates/strata-codegen/tests/golden/` holds the full haptics and
  secure-store golden trees; `tests/golden.rs` compares and checks idempotency.
  `scripts/check-codegen.mjs` now also runs the v1 golden check, so
  `pnpm check:codegen` covers G4. `vitest.config.ts` includes the generated
  golden contract suites, so `pnpm test` executes the emitted parity tests
  against both facades (851 tests total) instead of only snapshotting them.
- **Known limit:** the M1 haptics/secure-store native shim templates are still
  per-module. Generalizing arbitrary Class-B OS logic is not possible without a
  port brief; M3 will emit binding skeletons around the authored thin shim and
  add `migration/<module>/PORT.md`. The M2 compiler emits all non-glue outputs
  for every spec.

## [D-15] M2 view-spec syntax — RECORDED (M2)

- **Syntax:** a Class-C spec is a normal spec with `@class C` and
  `@view <ElementName>` on the interface doc. Property signatures are props;
  method signatures remain events.
- **Types:** props allow `string`, `number`, `boolean`, string-literal unions,
  `null` unions, and arrays of the three primitives. Unknown property types are
  rejected with spans.
- **Emission:** the view subclass contains only stored props with platform
  defaults; rendering wiring stays authored per plan §3.4. `registration.json`
  describes both the Lynx element name (`strata-<module>-view`) and the NitroUI
  view key for M3/M4 registrations.

## [D-16] M3 codegen v2 type matrix — RECORDED (M3)

- **Evidence (measured, not asserted):**
  - `@lynx-js/autolink-codegen@0.6.0` accepts primitives, arrays, `Record`, `Map`,
    `unknown`, `object`, `Promise<T>`, and top-level `T | null`. It rejects a
    union nested inside a generic because its parser splits on `|` before
    reading the generic (e.g. `Promise<Record<string, unknown> | null>`).
  - `nitrogen@0.37.2` rejects `unknown`, `object`, `any`, and bare `Map<K, V>`.
    It accepts `Record<K, V>` when `V` is a primitive or an inline variant union
    (`Record<string, string | number | boolean | null>`), `Promise<T | null>`,
    and named string-literal unions. A named alias that itself contains `null`
    is rejected; the nullable form must be written as `Alias | null`.
- **Decision:** keep one authoring spec and make route-specific widenings
  explicit in emitters:
  - IR and both TS facades preserve the precise type.
  - Lynx `types/index.d.ts` widens a union nested inside a generic to
    `Promise<any>` (or `any[]` for arrays). Top-level `T | null` and string
    literal unions stay widened to `string` as in [D-3].
  - Nitro specs map `unknown`/`object` to
    `Record<string, string | number | boolean | null>`, map `Map<K, V>` to
    `Record<K, V>`, and hoist string-literal unions to named aliases with
    `| null` kept at the use site.
- **Gate:** `pnpm check:types` builds a fixture spec through `strata-codegen`,
  then runs both pinned official generators and asserts the emitted shapes.
  `strata-codemod` continues to mark inferred `any` methods `needs_review` so
  the widening is visible in `migration/<module>/report.json`.

## [D-17] M3 `appearance` TS/package tracer cutover — RECORDED (M3)

- **Question:** can one W1 module ship the generated dual-engine facade from its
  package while the native envelope is still legacy?
- **Implemented (TS/package level):**
  - `packages/modules/appearance` now ships the generated `facade/`, `nitro/`,
    `nitro.json`, `contract/`, `demo/`, and `spec.ir.json`; legacy
    `src/index.ts` and the stale root `generated/` copy are removed. The
    autolink `src/generated/` output is retained as the `check-codegen` fixture.
  - `rslib.config.ts` runs two bundleless libs: `dist/lynx/index.js` and
    `dist/nitro/index.js`; declarations are emitted beside their facades
    (`dist/lynx/facade/lynx.d.ts`). `exports["."]` has only `types`,
    `strata:lynx`, `strata:nitro` — no `default`.
  - The playground opts in with `tools.rspack.resolve.conditionNames:
    ['strata:lynx']` (the merge behavior recorded in [D-0] Q-L5).
  - `module-facades` detects a dual-engine package from its `exports` and loads
    `facade/lynx.ts`; contract tests are discovered from
    `packages/modules/*/contract/**`.
- **Gates:** `pnpm build`, `pnpm typecheck`, `pnpm test` (921), `pnpm
  check:codegen` (66 modules), `pnpm check:types`, and `pnpm biome ci .` pass.
- **Known gap before native cutover:** generated Lynx facades bind
  `NativeModules.AppearanceModule`, while the legacy Android/iOS twins register
  `Appearance`; generated `lynx.lib.json` also says `com.strata.appearance`
  while the native package remains `com.strata.appearance` /
  `com.lynx.explorer.modules`. Do not overwrite the package `lynx.lib.json` or
  claim device runtime parity until the native envelope + module-name mapping
  are generated. Scale to the rest of W1 only after that mapping is decided.

## [D-18] M3 Lynx native-name override (`@native`) — RECORDED (M3)

- **Question:** how does a generated Lynx facade bind the legacy registered
  native module while the Nitro hybrid keeps its new `<Pascal>Module` name?
- **Implemented:** optional `@native <PascalCase>` on the spec interface. The
  default remains `<Pascal>Module` (so existing haptics/secure-store output is
  unchanged); `appearance` declares `@native Appearance`. `strata-codegen` now
  uses the override for:
  - `facade/lynx.ts` (`NativeModules.Appearance`),
  - the generated contract test's Lynx native map,
  - the generated registry row key.
  Nitro still emits `AppearanceModule` / `HybridAppearanceModule`.
- **Gates:** `cargo test -p strata-codegen`, `pnpm --filter @strata/appearance
  build`, `pnpm check:codegen`, and the appearance contract +
  `module-facades` suites pass.
- **Remaining gap (unchanged):** the package `lynx.lib.json` stays at
  `com.strata.appearance` until the native package/Android namespace rename is
  generated; do not copy the golden `com.strata.appearance` manifest yet.

## [D-19] M3 W1 package cutover — RECORDED (M3)

- **Question:** after [D-18] supplied the Lynx native-name mapping, should the
  remaining W1 packages adopt the dual-engine TS/package contract?
- **Decision:** yes. All 15 W1 packages now use the [D-17] layout: generated
  `facade/`, `contract/`, `demo/`, `nitro/`, `nitro.json`, `spec.ir.json`, and
  `types/`; `dist/lynx/index.js` + `dist/nitro/index.js`; exports are
  `types` / `strata:lynx` / `strata:nitro` only. Legacy `src/index.ts` and the
  stale root `generated/` copies are removed; `src/generated/` stays for
  `check-codegen`.
- **Consumer migration:** playground info hooks and `host-sync` now call the
  generated per-module instances; `ModsShowcase` uses a local
  `useNetworkStateAsync` hook around `network.getNetworkStateAsync()`.
  `device.supportedCpuArchitectures()` is dropped because the pinned Lynx
  autolink codegen still cannot express the array mapping; `deviceInfo` keeps
  the field as `undefined`.
- **Gates:** `pnpm build`, `pnpm typecheck`, `pnpm test` (986),
  `pnpm check:codegen` (66), `pnpm check:types`, `pnpm biome ci .`, and
  `cargo fmt/clippy/test --workspace` pass.
- **Remaining gap (unchanged):** package `lynx.lib.json` / Android namespace
  rename (`com.strata.*`) is still not generated; do not claim device runtime
  parity for the W1 native twins yet.

## [D-20] M3 generated Lynx manifest + native class names — RECORDED (M3)

- **Question:** how can W1 packages ship generated `lynx.lib.json` and
  `types/index.d.ts` while their legacy Android/iOS twins still register the
  `com.strata.*` package and the autolink `src/generated/` fixture must stay
  byte-stable?
- **Implemented:** optional `@native-package <dotted.package>` on the spec
  interface. It overrides the generated manifest name/Android package; absent,
  the default stays `com.strata.<module>`. All 15 W1 specs pin the current
  legacy package (for example `com.strata.appearance`), so their package
  `lynx.lib.json` files are now generated artifacts with no runtime change.
- **Type-name alignment:** `types/index.d.ts` now uses the `@native` override
  for its class name (default `<Pascal>Module`). This reproduces legacy names
  such as `ApplicationModule`, `Appearance`, and `Linking`.
- **Remaining drift:** five W1 specs (`clipboard`, `env-info`,
  `intent-launcher`, `network`, `splash-screen`) still emit precise
  `Promise<T>`/`Record` types where the legacy autolink types used `any` or
  non-promise returns. Their package `types/index.d.ts` stay on the legacy
  shape until the native envelope is regenerated; the other ten are generated.
- **Gates:** `cargo test --workspace`, `pnpm build`, `pnpm typecheck`,
  `pnpm test` (986), `pnpm check:codegen` (66), `pnpm check:types`, and
  `pnpm biome ci .` pass. Package `lynx.lib.json` / `nitro.json` are formatter-
  exempt generated JSON, like `spec.ir.json`.

## [D-21] M3 W2 secure-store dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `secure-store` over to the W1 dual-engine shape
  while its legacy public API is async (`setItemAsync` / `getItemAsync`)?
- **Implemented:** the M1 spec is reconciled to the legacy public surface:
  sync `isAvailable(): boolean`, async `setItemAsync(key, value): Promise<void>`,
  `getItemAsync(key): Promise<string | null>`, `deleteItemAsync(key): Promise<void>`,
  and `isAvailableAsync(): Promise<boolean>`. The spec keeps
  `@native-package com.strata.securestore` so `lynx.lib.json` retains the legacy
  native package while the package cutover happens.
- **Package cutover:** `@strata/secure-store` now ships generated `facade/`,
  `types/`, `contract/`, `demo/`, `nitro/`, `spec.ir.json`, dual-engine exports,
  and the W1 `rslib.config.ts` / `tsconfig.json`. Legacy `src/index.ts` and the
  root `generated/` copies are removed; `src/generated/` stays for
  `check-codegen`. Native integration and `com.strata.*` namespace cutover are
  intentionally deferred.
- **Glue:** secure-store glue (`crates/strata-codegen/src/glue_secure_store.rs`)
  and `scripts/check-glue.mjs` now compile against `SecureStoreModuleSpec` with
  async selectors. While doing so, the stale haptics glue was aligned with
  D-20's `HapticsModuleSpec` name and void Java/ObjC returns; secure-store's
  `isAvailable` ObjC glue now returns `BOOL`.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:glue`,
  `pnpm build`, `pnpm typecheck`, `pnpm test` (992), `pnpm check:codegen` (66),
  `pnpm check:types`, and `pnpm biome ci .` pass.

## [D-22] M3 W2 sqlite portable core + dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `sqlite` over to the dual-engine shape while
  replacing the legacy in-memory Android/iOS mirrors with a portable core?
- **Implemented:** the spec exposes the legacy surface (`openDatabase`,
  `execSync`, `getAllSync`) as typed row arrays, keeps
  `@native-package com.strata.sqlite`, and ships generated `facade/`, `types/`,
  `contract/`, `demo/`, `nitro/`, `spec.ir.json`, `lynx.lib.json`, and
  `nitro.json`.
- **Rust core:** `crates/strata-m-sqlite` pins `rusqlite` 0.32.1 (bundled
  libsqlite3). It owns open/exec/query decoding, returns typed `Value` rows, and
  never panics. Tests cover in-memory round-trips, file persistence, the
  `SQLite format 3\0` header, and non-result statements.
- **Package cutover:** `@strata/sqlite` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and publish-readiness
  now consume `@strata/sqlite`. Native shims/namespace cutover are intentionally
  deferred like W1 and secure-store.
- **DB compatibility:** the W2 file-format gate is represented by the core's
  file round-trip test and pinned engine page format; legacy DB fixtures are
  still required before native integration is declared complete.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 18 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (998),
  `pnpm check:types`, and `pnpm biome ci .` pass.

## [D-23] M3 W2 crypto portable core + dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `crypto` over to the dual-engine shape while
  replacing the CommonCrypto/JCA twins with a portable core?
- **Implemented:** the spec exposes the legacy surface (`getRandomBytes`,
  `randomUUID`, `getRandomBytesAsync`, `digestString`, `digestStringAsync`),
  keeps `@native-package com.strata.crypto`, and ships generated `facade/`,
  `types/`, `contract/`, `demo/`, `nitro/`, `spec.ir.json`, `lynx.lib.json`,
  and `nitro.json`. The legacy `any` async returns resolve to
  `Promise<string | null>` from native evidence (both twins return the sync
  result directly, `null` on failure).
- **Rust core:** `crates/strata-m-crypto` pins RustCrypto `sha1`/`sha2`/
  `md-5` 0.10, `base64` 0.22, `rand` 0.8 (OsRng). It owns digest/encoding
  semantics (HEX default, case-insensitive algorithms incl. `SHA-256`
  spelling), the `1..=1024` random-bytes bound, and lowercase UUID v4
  formatting; typed errors, never panics. Tests are known-answer vectors
  for MD5/SHA1/SHA256/SHA384/SHA512 plus bounds and UUID-shape checks.
- **Package cutover:** `@strata/crypto` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume `@strata/crypto`. Native shims/namespace
  cutover are intentionally deferred like W1, secure-store, and sqlite.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 19 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1008),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-24] M3 W2 contacts portable core + dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `contacts` over to the dual-engine shape while
  unifying the divergent CNContactStore/ContactsContract permission and
  counting logic in a portable core?
- **Implemented:** the spec exposes the legacy surface (`permissionsAsync`,
  `requestPermission`, `contactCount`, `containerCount`), keeps
  `@native-package com.strata.contacts`, and ships generated `facade/`,
  `types/`, `contract/`, `demo/`, `nitro/`, `spec.ir.json`, `lynx.lib.json`,
  and `nitro.json`. The legacy `any` permission return resolves to
  `Promise<Record<string, unknown>>` from native evidence (`{status,
  granted}` on both twins).
- **Rust core:** `crates/strata-m-contacts` (no external crates) owns
  permission-status normalization (`from_ios_authorization` maps
  CNAuthorizationStatus 3→granted, 2→denied, everything else→undetermined,
  matching the legacy ternary; `from_android_permission` maps the boolean
  self-permission), the `{status, granted}` snapshot, and gated counting
  (identifiers deduped, empties dropped, counts `0` unless granted — the
  Android early-return and the iOS enumeration failure agree). Tests cover
  both platform mappings, string round-trips, and the count gate.
- **Package cutover:** `@strata/contacts` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume `@strata/contacts`. `requestPermission`
  remains a pure OS shim (system dialog); native integration and the
  `com.strata.*` namespace cutover are intentionally deferred like prior
  waves.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 20 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1016),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-25] M3 W2 file-system portable core + dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `file-system` over to the dual-engine shape while
  replacing the NSFileManager/java.io.File sandbox twins with a portable core?
- **Implemented:** the spec exposes the legacy surface (`writeAsStringAsync`,
  `readAsStringAsync`, `getInfoAsync`, `makeDirectoryAsync`, `deleteAsync`),
  keeps `@native-package com.strata.filesystem`, and ships generated
  `facade/`, `types/`, `contract/`, `demo/`, `nitro/`, `spec.ir.json`,
  `lynx.lib.json`, and `nitro.json`. The five legacy `any` returns resolve
  to `Promise<void>` / `Promise<string>` /
  `Promise<Record<string, unknown>>` / `Promise<boolean>` /
  `Promise<boolean | null>` from native + legacy-facade evidence (the
  codemod's Record/void fallbacks for mkdir/delete were corrected).
- **Rust core:** `crates/strata-m-file-system` (std only) owns sandbox
  resolution (empty rejected, one leading `/` stripped, any `..`
  substring rejected — the exact legacy rule), UTF-8 read/write with
  parent creation, info snapshots, mkdir, and recursive delete under a
  shim-supplied root. Typed errors (`EmptyPath`, `EscapesSandbox`, `Io`),
  never panics. Documented divergences: strict UTF-8 decoding (Android
  lossy-replaces), directory size `0` (iOS reports directory bytes),
  non-atomic writes (iOS `atomically:YES`).
- **Package cutover:** `@strata/file-system` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume `@strata/file-system`. Native integration
  and the `com.strata.*` namespace cutover are intentionally deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 21 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1026),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-26] M3 W2 image portable core + dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `image` over when both legacy twins are pure
  stubs (every method a no-op returning `0`/`false`)?
- **Implemented:** the spec exposes the legacy surface (`getCacheSize`,
  `clearCache`, `prefetch`, `isImageLoading`, `cancelLoading`), keeps
  `@native-package com.strata.image`, and adds `@native Image` because the
  legacy Lynx registration name is `Image`, not `ImageModule`. Generated
  `facade/`, `types/`, `contract/`, `demo/`, `nitro/`, `spec.ir.json`,
  `lynx.lib.json`, and `nitro.json` ship as usual.
- **Rust core:** `crates/strata-m-image` (std only) implements the intended
  Expo semantics the stubs never had: `ImageCache` tracks in-flight URIs
  and cached byte sizes (`prefetch` starts only non-empty, uncached,
  not-loading URIs; `complete_prefetch` records the size; `clear_cache`
  evicts entries but keeps in-flight loads). No panics.
- **Package cutover:** `@strata/image` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume `@strata/image`. Actual image fetching
  remains a native-shim duty (reporting completion into the core); native
  integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 22 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1036),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-27] M3 W2 image-manipulator portable core + dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `image-manipulator` over given the legacy
  surface drift (`manipulateAsync` in the Android twin + facade but absent
  from legacy `types/` and the iOS twin)?
- **Implemented:** the spec carries the full intended surface
  (`manipulateAsync`, `isAvailableAsync`), keeps
  `@native-package com.strata.imagemanipulator`, and adds
  `@native ImageManipulator`. Generated `facade/`, `types/`, `contract/`,
  `demo/`, `nitro/`, `spec.ir.json`, `lynx.lib.json`, and `nitro.json` ship
  as usual; autolink regeneration now includes `manipulateAsync` in the
  Android/iOS generated specs.
- **Rust core:** `crates/strata-m-image-manipulator` (serde_json 1.x) owns
  availability (`is_available(uri, exists)`) and plan parsing: string and
  Expo-object actions (resize/rotate/flip/crop, unknown actions preserved)
  plus save options (`compress` ∈ 0..=1, format jpeg/png/webp). Typed
  errors, never panics. Native shims execute the validated plan — the iOS
  twin must grow a real `manipulateAsync` during native integration.
- **Package cutover:** `@strata/image-manipulator` uses the W1
  `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts` and root
  `generated/` are removed, `src/generated/` stays for `check-codegen`.
  Playground and publish-readiness now consume `@strata/image-manipulator`.
  Native integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 23 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1040),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-28] M3 W2 standard-web-crypto portable core + dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `standard-web-crypto` over, reusing the W2
  crypto core without duplicating digest/random logic?
- **Implemented:** the spec exposes the legacy surface (`isAvailableAsync`,
  `randomBytesAsync`, `digestAsync`), keeps
  `@native-package com.strata.standardwebcrypto`, and adds
  `@native StandardWebCrypto`. Generated `facade/`, `types/`, `contract/`,
  `demo/`, `nitro/`, `spec.ir.json`, `lynx.lib.json`, and `nitro.json` ship
  as usual.
- **Rust core:** `crates/strata-m-standard-web-crypto` depends on
  `strata-m-crypto` and owns only the WebCrypto-specific layer:
  substring algorithm resolution with SHA-256 default, empty-data → `""`
  (Android twins' rule), and legacy string-length parsing (trim + strict
  integer; unparsable/non-positive → `""`). One deliberate divergence:
  lengths cap at 1024 bytes instead of the legacy unbounded allocation
  (the iOS twin stack-allocates). Typed errors, never panics.
- **Package cutover:** `@strata/standard-web-crypto` uses the W1
  `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts` and root
  `generated/` are removed, `src/generated/` stays for `check-codegen`.
  Playground and publish-readiness now consume
  `@strata/standard-web-crypto`. Native integration and the `com.strata.*`
  cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 24 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1046),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-29] M3 W2 blob portable core + dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `blob` over, replacing the twin in-memory
  stores and the hand-written JS `Blob` class with generated artifacts?
- **Implemented:** the spec keeps the legacy signatures verbatim
  (`create`, `size`, `type`, `slice`, `bytes`, `text`, `arrayBuffer`),
  `@native-package com.strata.blob`, and generated `facade/`, `types/`,
  `contract/`, `demo/`, `nitro/`, `spec.ir.json`, `lynx.lib.json`,
  `nitro.json`.
- **Rust core:** `crates/strata-m-blob` (base64 0.22, shared
  `strata-m-crypto` UUID v4) owns the process-scoped registry and the
  legacy semantics: missing-id defaults (0/`""`/`null`), slice clamping
  (`s<0→0`, `e>len||e<0→len`, `s>e→s=e` after double truncation — note
  `e<0` means `len`, not Web-Blob relative indexing), strict base64
  decode with invalid→empty (Android rule; iOS ignore-unknown is the
  documented divergence), strict UTF-8 `text`. No panics.
- **Package cutover:** `@strata/blob` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` (including the hand-written JS
  `Blob` class) and root `generated/` are removed, `src/generated/`
  stays for `check-codegen`. There is no playground showcase hook for
  this module; only the workspace dependency changed. publish-readiness
  now consumes `@strata/blob`. Native integration and the `com.strata.*`
  cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 25 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1060),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-30] M3 W2 calendar portable core + dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `calendar` over when the legacy twins are
  mostly stubs (Android empty lists, iOS hardcoded permissions)?
- **Implemented:** the spec exposes the legacy surface (`getCalendars`,
  `getEvents`, `requestPermissions`, `getPermissions`, `createEvent`),
  keeps `@native-package com.strata.calendar`, adds `@native Calendar`,
  and resolves the legacy `any` returns to typed arrays/records from the
  legacy facade's own typings. Generated artifacts ship as usual.
- **Rust core:** `crates/strata-m-calendar` (std + shared
  `strata-m-contacts`) owns calendar parsing (missing fields → `""`),
  ISO range validation/filtering (lexicographic overlap), draft
  validation (non-empty title, end strictly after start), and
  `event-<millis>` id shaping. Permission snapshots reuse the contacts
  core. Typed errors, never panics. Native shims still read
  EventKit/the Android provider and write events.
- **Package cutover:** `@strata/calendar` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume `@strata/calendar`. Native integration
  and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 26 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1070),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-31] M3 W2 media-library portable core + dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `media-library` over, unifying the Photos and
  MediaStore permission/album logic?
- **Implemented:** the spec exposes the legacy surface (`permissionsAsync`,
  `requestPermission`, `albumsAsync`, `assetsAsync`), keeps
  `@native-package com.strata.medialibrary`, and resolves returns to
  Promise<Record>/Promise<Array<Record>> from native + legacy-facade
  evidence (codemod Record fallback for `albumsAsync` corrected).
- **Rust core:** `crates/strata-m-media-library` (std + shared
  `strata-m-contacts`) owns PH authorization mapping (raw values match
  CN), permission-gated album grouping (title-keyed, counts summed,
  first-seen order), and asset pagination summaries with saturating
  arithmetic. Typed values only, never panics. The Android twin's
  `assetCount: 0` limitation stays a shim gap.
- **Package cutover:** `@strata/media-library` uses the W1
  `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts` and root
  `generated/` are removed, `src/generated/` stays for `check-codegen`.
  Playground and publish-readiness now consume `@strata/media-library`.
  Native integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 27 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1078),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-32] M3 W2 music-library portable core + dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `music-library` (a retained Strata original
  with no upstream Expo module) over to the dual-engine shape?
- **Implemented:** the spec exposes the legacy surface verbatim
  (`getAlbums`, `getSongs`, `requestPermissions`, `getPermissions`),
  keeps `@native-package com.strata.musiclibrary`, adds
  `@native MusicLibrary`, and resolves list returns to typed arrays from
  the legacy facade's typings (codemod Record fallback corrected).
- **Rust core:** `crates/strata-m-music-library` (std + shared
  `strata-m-contacts`) owns album/song parsing (missing strings → `""`,
  negative durations → `0`), per-album filtering (empty albumId returns
  all songs — legacy `getSongs('')` behavior), and saturating duration
  totals. No panics. The Android demo-track stub stays a shim gap.
- **Package cutover:** `@strata/music-library` uses the W1
  `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts` and root
  `generated/` are removed, `src/generated/` stays for `check-codegen`.
  Playground and publish-readiness now consume `@strata/music-library`.
  Native integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 28 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1086),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-33] M3 W2 health portable core + dual-engine cutover — RECORDED (M3)

- **Question:** how do we cut `health` (no upstream Expo module; iOS stub
  vs Android hard-coded maps) over to a portable core?
- **Implemented:** the spec exposes the legacy surface (`isAvailableAsync`,
  `permissionsAsync`, `requestPermissionsAsync`, `recordsAsync`,
  `writeRecordsAsync`), keeps `@native-package com.strata.health`, adds
  `@native Health`, and resolves returns per the legacy facade types
  (codemod `void` fallback for `writeRecordsAsync` corrected; the iOS
  bare-array `recordsAsync` stub is a documented divergence).
- **Rust core:** `crates/strata-m-health` (serde_json + shared
  `strata-m-contacts`/`strata-m-calendar`) owns availability passthrough,
  permission snapshots, permission-request parsing (JSON array or comma
  list, deduped), record query parsing/filtering (kind + ISO overlap +
  limit), and write-record validation (shared range check, finite
  values). Typed errors, never panics.
- **Package cutover:** `@strata/health` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume `@strata/health`. Native integration and
  the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 29 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1096),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-34] M3 W3 camera Class-B cutover + `@permission` pilot — RECORDED (M3)

- **Question:** how do we start W3 (camera + permission-heavy modules)
  while proving the `@permission` annotation flow end-to-end?
- **Implemented:** the spec is Class B (no Rust core; AVFoundation /
  Camera2 shims keep the logic), keeps `@native-package com.strata.camera`,
  and annotates permission methods from the frozen `docs/permissions/`
  data: CAMERA/`NSCameraUsageDescription` on camera reads+request,
  RECORD_AUDIO/`NSMicrophoneUsageDescription` on microphone reads.
  Permissions land in `spec.ir.json` (verified). List/permission returns
  resolve to `string[]` / `Promise<Record<...>>` from the legacy facade
  (codemod boolean fallback corrected).
- **Package cutover:** `@strata/camera` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume `@strata/camera`. Native integration and
  the `com.strata.*` cutover are deferred. The 13 host views remain in
  the playground host pending the apps/go dual-registration pass.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 30 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1118),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-35] M3 W3 location Class-B cutover — RECORDED (M3)

- **Question:** how do we cut `location` over following the camera
  `@permission` pilot?
- **Implemented:** Class-B spec (no Rust core) with
  `@native-package com.strata.location` and per-method `@permission`
  annotations from frozen `docs/permissions/` data (foreground:
  `ACCESS_FINE_LOCATION` / `NSLocationWhenInUseUsageDescription`).
  Returns resolve to records per the legacy facade typings. Generated
  artifacts ship as usual.
- **Package cutover:** `@strata/location` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume `@strata/location`. Native integration
  and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 31 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1126),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-36] M3 W3 notifications Class-B cutover — RECORDED (M3)

- **Question:** how do we annotate notification permissions when iOS has
  no Info.plist usage key?
- **Implemented:** Class-B spec with `@native-package
  com.strata.notifications` and Android-only `@permission
  android:android.permission.POST_NOTIFICATIONS` annotations from the
  frozen `docs/permissions/` data (verified in `spec.ir.json`); no iOS
  target invented. Returns resolve per the legacy facade typings.
- **Package cutover:** `@strata/notifications` uses the W1
  `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts` and root
  `generated/` are removed, `src/generated/` stays for `check-codegen`.
  Playground and publish-readiness now consume `@strata/notifications`.
  Native integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 32 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1136),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-37] M3 W3 image-picker Class-B cutover — RECORDED (M3)

- **Question:** how do we cut `image-picker` over given its legacy
  callback-style `*Async(cb)` surface?
- **Implemented:** Class-B spec with `@native-package
  com.strata.imagepicker`; callback forms resolve to Promises (the
  legacy facade already wrapped them that way); launches are
  `@thread main @async` (picker presentation), reads `@thread js`;
  `@permission` annotations from frozen data (CAMERA, READ_MEDIA_IMAGES
  + NSPhotoLibraryUsageDescription). No Rust core.
- **Package cutover:** `@strata/image-picker` uses the W1
  `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts` and root
  `generated/` are removed, `src/generated/` stays for `check-codegen`.
  Playground and publish-readiness now consume `@strata/image-picker`.
  Native integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 33 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1148),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-38] M3 W3 local-authentication Class-B cutover — RECORDED (M3)

- **Question:** how do we cut `local-authentication` over given its
  callback-style `authenticateAsync` and sync/async getter pairs?
- **Implemented:** Class-B spec with `@native-package
  com.strata.localauthentication`; async getters are Promises per the
  legacy facade typings (codemod number/Record fallbacks corrected);
  `authenticateAsync` is `@thread main @async` with the biometrics
  `@permission` annotation from frozen data. No Rust core.
- **Package cutover:** `@strata/local-authentication` uses the W1
  `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts` and root
  `generated/` are removed, `src/generated/` stays for `check-codegen`.
  Playground and publish-readiness now consume
  `@strata/local-authentication`. Native integration and the
  `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 34 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1166),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-39] M3 W3 speech Class-B cutover — RECORDED (M3)

- **Question:** how do we cut the tiny TTS status surface `speech` over?
- **Implemented:** Class-B spec with `@native-package com.strata.speech`;
  `voices()` resolves to a typed record array (codemod Record fallback
  corrected); no `@permission` annotation (playback-only, no recording).
  No Rust core.
- **Package cutover:** `@strata/speech` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume `@strata/speech`. Native integration and
  the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 35 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1172),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-40] M3 W3 sensors Class-B cutover — RECORDED (M3)

- **Question:** how do we cut `sensors` over, restoring the nullable
  sync-getter union the codemod dropped?
- **Implemented:** Class-B spec with `@native-package com.strata.sensors`;
  sync getters `Record<string, unknown> | null`, async getters
  `Promise<Record<string, unknown>>`, per the legacy facade's
  `SensorReading` typings. No Rust core, no permission annotations.
- **Package cutover:** `@strata/sensors` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume `@strata/sensors`. Native integration and
  the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 36 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1184),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-41] M3 W3 audio Class-B cutover — RECORDED (M3)

- **Question:** how do we cut the playback-only `audio` surface over?
- **Implemented:** Class-B spec with `@native-package com.strata.audio`
  and `@native Audio` (legacy registration name); `getStatus` resolves
  to a record per the legacy facade; no `@permission` annotation
  (playback only). No Rust core.
- **Package cutover:** `@strata/audio` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume `@strata/audio`. Native integration and
  the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 37 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1194),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-42] M3 W3 brightness + screen-orientation Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut the two simple OS-config modules over,
  following the facade's async return typings where codemod fell back?
- **Implemented:** Class-B specs with `@native-package
  com.strata.brightness` / `com.strata.screenorientation`; async
  returns per legacy facade (brightness reads `Promise<string>`;
  orientation getters `Promise<number>`/`Promise<boolean>`, codemod
  fallbacks corrected). No Rust cores.
- **Package cutover:** `@strata/brightness` and
  `@strata/screen-orientation` use the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are
  removed in both, `src/generated/` stays for `check-codegen`.
  Playground and publish-readiness now consume both. Native integration
  and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 39 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1238),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-43] M3 W3 haptics package cutover — RECORDED (M3)

- **Question:** how do we finish the M1 haptics pilot as a W3 package
  cutover?
- **Implemented:** the pre-existing pilot spec (Class B, `@thread main`
  sync commands) now generates the full dual-engine package:
  `@strata/haptics` with generated `facade/`, `types/`, `contract/`,
  `demo/`, `glue/`, `nitro/`, `spec.ir.json`. Legacy numeric
  `*Async(number)` surface is superseded by the pilot API (breaking
  change authorized by the plan).
- **Package cutover:** W1 `rslib.config.ts` / `tsconfig.json`; legacy
  `src/index.ts` and root `generated/` are removed, `src/generated/`
  stays for `check-codegen`. The playground showcase makes no native
  calls; only its workspace dependency changed. Native integration and
  the `com.strata.*` cutover are deferred (pilot glue already emitted).
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 39 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test`,
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-44] M3 W3 cellular Class-B cutover — RECORDED (M3)

- **Question:** how do we cut `cellular` over, following the legacy
  facade's async return typings where the codemod fell back to Record?
- **Implemented:** Class-B spec with `@native-package com.strata.cellular`;
  async getters `Promise<number>`/`Promise<string>` per facade. No Rust
  core, no permission annotations.
- **Package cutover:** `@strata/cellular` uses the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are removed,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume `@strata/cellular`. Native integration
  and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 40 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1262),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-45] M3 W3 constants + font Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut `constants` and `font` over, following
  facade evidence where the codemod fell back?
- **Implemented:** Class-B specs with `@native-package
  com.strata.constants` / `com.strata.font`; `systemFonts`/`loadedFonts`
  resolve to `string[]` per facade; font `loadAsync` stays synchronous
  void per facade despite its name. No Rust cores.
- **Package cutover:** `@strata/constants` and `@strata/font` use the W1
  `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts` and root
  `generated/` are removed in both, `src/generated/` stays for
  `check-codegen`. Playground and publish-readiness now consume both.
  Native integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 42 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1286),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-46] M3 W3 asset + localization Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut `asset` and `localization` over, following
  facade evidence where Async names/codemod fallbacks diverged?
- **Implemented:** Class-B specs with `@native-package
  com.strata.asset` (+ `@native Asset`) / `com.strata.localization`;
  asset methods stay synchronous per facade+natives despite `Async`
  names; localization lists resolve to typed arrays. No Rust cores.
- **Package cutover:** `@strata/asset` and `@strata/localization` use
  the W1 `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts` and
  root `generated/` are removed in both, `src/generated/` stays for
  `check-codegen`. Playground and publish-readiness now consume both.
  Native integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 44 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1296),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-47] M3 W3 app-integrity + auth-session Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut `app-integrity` and `auth-session` over,
  following facade evidence where Async names mislead?
- **Implemented:** Class-B specs with `@native-package
  com.strata.appintegrity` / `com.strata.authsession` and `@native`
  legacy names; sync/Promise shapes per legacy facade (app-integrity
  token callback → Promise; auth-session all sync). No Rust cores.
- **Package cutover:** `@strata/app-integrity` and `@strata/auth-session`
  use the W1 `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts`
  and root `generated/` are removed in both, `src/generated/` stays for
  `check-codegen`. Playground and publish-readiness now consume both.
  Native integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 46 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1308),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-48] M3 W3 background-fetch + background-task Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut the background-scheduling pair over,
  following facade evidence where Async names mislead?
- **Implemented:** Class-B specs with `@native-package
  com.strata.backgroundfetch` / `com.strata.backgroundtask` and
  `@native` legacy names; all methods synchronous per facade (codemod
  Promise lifts corrected); background-fetch register/unregister carry
  the frozen-data `@permission ios:UIBackgroundModes` declaration
  (Android implicit). No Rust cores.
- **Package cutover:** `@strata/background-fetch` and
  `@strata/background-task` use the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are
  removed in both, `src/generated/` stays for `check-codegen`.
  Playground and publish-readiness now consume both. Native integration
  and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 48 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1322),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-49] M3 W3 document-picker + screen-capture Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut the picker/capture pair over, following
  facade evidence where Async names mislead?
- **Implemented:** Class-B specs with `@native-package
  com.strata.documentpicker` / `com.strata.screencapture` and `@native`
  legacy names; all methods synchronous per facade (codemod Promise
  lifts corrected); document presentation `@thread main`. No Rust
  cores, no permission annotations (system pickers / secure-window
  toggles need none).
- **Package cutover:** `@strata/document-picker` and
  `@strata/screen-capture` use the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are
  removed in both, `src/generated/` stays for `check-codegen`.
  Playground and publish-readiness now consume both. Native integration
  and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 50 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1336),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-50] M3 W3 mail-composer + sharing Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut the composer/share pair over, including
  mail-composer's types-omitted `composeAsync`?
- **Implemented:** Class-B specs with `@native-package
  com.strata.mailcomposer` / `com.strata.sharing` (+ `@native Sharing`);
  client lists `string[]` per facade; `composeAsync` added from
  twin+facade+playground evidence (`@thread main @async`); sharing
  stays `@sync` per facade. No Rust cores.
- **Package cutover:** `@strata/mail-composer` and `@strata/sharing`
  use the W1 `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts`
  and root `generated/` are removed in both, `src/generated/` stays for
  `check-codegen`. Playground and publish-readiness now consume both.
  Native integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 52 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1350),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-51] M3 W3 navigation-bar + print Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut the bar-styling/print pair over?
- **Implemented:** Class-B specs with `@native-package
  com.strata.navigationbar` / `com.strata.print` and `@native` legacy
  names; print `printAsync` stays `@thread main @sync` per facade
  (codemod Promise lift corrected). No Rust cores.
- **Package cutover:** `@strata/navigation-bar` and `@strata/print` use
  the W1 `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts` and
  root `generated/` are removed in both, `src/generated/` stays for
  `check-codegen`. Playground and publish-readiness now consume both.
  Native integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 54 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1364),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-52] M3 W3 quick-actions + sms Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut the shortcuts/composer pair over?
- **Implemented:** Class-B specs with `@native-package
  com.strata.quickactions` / `com.strata.sms` (+ `@native Sms`);
  shortcut lists resolve to typed record arrays (codemod fallbacks
  corrected); `sendSMS` is `@thread main @sync` with the Android-only
  frozen `@permission` annotation. No Rust cores.
- **Package cutover:** `@strata/quick-actions` and `@strata/sms` use
  the W1 `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts` and
  root `generated/` are removed in both, `src/generated/` stays for
  `check-codegen`. Playground (sms hook + deps) and publish-readiness
  now consume both. Native integration and the `com.strata.*` cutover
  are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 56 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1376),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-53] M3 W3 link-preview + network-addons Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut the metadata/network-addons pair over?
- **Implemented:** Class-B specs with `@native-package
  com.strata.linkpreview` / `com.strata.networkaddons` (+ `@native
  NetworkAddons`); network-addons stays synchronous per facade
  (codemod Promise lifts corrected). No Rust cores.
- **Package cutover:** `@strata/link-preview` and
  `@strata/network-addons` use the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are
  removed in both, `src/generated/` stays for `check-codegen`.
  Playground (network-addons hook + deps) and publish-readiness now
  consume both. Native integration and the `com.strata.*` cutover are
  deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 58 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1384),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-54] M3 W3 receive-sharing + task-manager Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut the intent-delivery/task-registry pair over?
- **Implemented:** Class-B specs with `@native-package
  com.strata.receivesharing` / `com.strata.taskmanager` (+ `@native
  TaskManager`); shapes per legacy facade (receive-sharing intent/
  listener Promise forms, sync has-intent boolean; task-manager all
  sync, `string[]` task list). No Rust cores.
- **Package cutover:** `@strata/receive-sharing` and
  `@strata/task-manager` use the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are
  removed in both, `src/generated/` stays for `check-codegen`.
  Playground (task-manager hook + deps) and publish-readiness now
  consume both. Native integration and the `com.strata.*` cutover are
  deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 60 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1396),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-55] M3 W3 updates + tracking-transparency Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut the OTA/ATT pair over?
- **Implemented:** Class-B specs with `@native-package
  com.strata.updates` / `com.strata.trackingtransparency` (+ `@native
  TrackingTransparency`); updates async records per types/facade;
  tracking request annotated `@permission
  ios:NSUserTrackingUsageDescription` from frozen raw iOS docs. No
  Rust cores.
- **Package cutover:** `@strata/updates` and
  `@strata/tracking-transparency` use the W1 `rslib.config.ts` /
  `tsconfig.json`; legacy `src/index.ts` and root `generated/` are
  removed in both, `src/generated/` stays for `check-codegen`.
  Playground (tracking hook + deps) and publish-readiness now consume
  both. Native integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 62 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1410),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-56] M3 W3 video + video-thumbnails Class-B cutovers — RECORDED (M3)

- **Question:** how do we cut the player/thumbnail pair over?
- **Implemented:** Class-B specs with `@native-package com.strata.video`
  / `com.strata.videothumbnails` and `@native` legacy names; all
  methods synchronous per facade (video-thumbnails codemod Promise
  lifts corrected). No Rust cores.
- **Package cutover:** `@strata/video` and `@strata/video-thumbnails`
  use the W1 `rslib.config.ts` / `tsconfig.json`; legacy `src/index.ts`
  and root `generated/` are removed in both, `src/generated/` stays for
  `check-codegen`. Playground and publish-readiness now consume both.
  Native integration and the `com.strata.*` cutover are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 64 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1424),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-57] M3 W4 apple-authentication + live-photo Class-B cutovers (final modules) — RECORDED (M3)

- **Question:** how do we finish the 66-module migration with the two
  remaining iOS-leaning modules?
- **Implemented:** Class-B specs with `@native-package
  com.strata.appleauthentication` / `com.strata.livephoto` and
  `@native` legacy names; shapes per legacy facade (apple availability
  sync, credential callbacks → Promises; live-photo async booleans).
  Manifests keep both platforms (legacy twins exist on both; Android
  remains an honest unavailable stub until native integration). No
  Rust cores.
- **Package cutover:** `@strata/apple-authentication` and
  `@strata/live-photo` use the W1 `rslib.config.ts` / `tsconfig.json`;
  legacy `src/index.ts` and root `generated/` are removed in both,
  `src/generated/` stays for `check-codegen`. Playground and
  publish-readiness now consume both; the dual-engine set now covers
  all 66 modules. Native integration and the `com.strata.*` cutover
  are deferred.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 66 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1436),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-58] M3 W3/W4 host-view Class-C skeletons — RECORDED (M3)

- **Question:** how do we bring the 13 ObjC host views into the
  spec-driven pipeline without pretending rendering is ported?
- **Implemented:** 13 Class-C specs under
  `packages/playground/views/spec/` (`@module view-*`, `@class C`,
  `@view Strata*View`) with props lifted from the `LYNX_PROP_SETTER`
  signatures (hyphenated legacy names → camelCase identifiers).
  Generated per-view Swift/Kotlin prop skeletons +
  `registration.json` dual-engine maps live in
  `packages/playground/views/<module>/`; golden coverage via
  `generate --all` (79 modules). All 13 Swift skeletons pass
  `swiftc -typecheck`; Kotlin skeletons compile against android.jar.
  Generator fix: props colliding with UIView owners (`tintColor`,
  `backgroundColor`) emit suffixed Swift names (`*Value`), unit-tested;
  Record props skeletonize as String (documented limitation).
- **Deferred:** rendering-logic port from the ObjC views, Lynx-side
  kebab prop aliasing, and Strata Go dual registration (M4 parity
  hardening + M7). Host ObjC views remain the live rendering path;
  playground bundle unchanged.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 79 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1443),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-59] M4 @strata/react core + generated docs + gradient rendering pilot — RECORDED (M4)

- **Question:** what is the first verifiable M4 slice (view parity +
  `@strata/react` + docs skeleton) achievable in this environment?
- **Implemented:**
  - `@strata/react` (`packages/react`): hand-written helper layer —
    `useResource(load, deps)` returning `{value, loading, error}` for
    sync and async facade calls alike, plus Suspense-shaped
    `createResource` (`read()` throws the in-flight Promise). Tests
    mock `@lynx-js/react` hooks (same pattern as module-facades).
    Per-module generated hooks remain future codegen work; the helper
    layer is the shared contract they will sit on.
  - `strata-codegen` now emits `docs/<module>.md` API pages per spec
    (methods/props tables, permissions); `scripts/gen-docs.mjs`
    collects golden pages into the `apps/docs/` skeleton (79 pages +
    index, biome-excluded as generated).
  - Linear-gradient rendering pilot: generator templates keyed on
    `StrataLinearGradientView` port the ObjC logic (CAGradientLayer
    colors/locations/start/end + hex parsing; Kotlin GradientDrawable
    colors). Swift verified with `swiftc -typecheck`, Kotlin compiles
    against android.jar; unit-tested. Other 12 views remain prop-only
    skeletons (record props skeletonize as String) until templated.
  - Generator fix: Class-C specs no longer emit empty contract suites
    (vitest "No test found" failures); golden byte-comparison remains
    the view gate. Playground tsconfig excludes the views tree.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 79 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1443),
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass;
  Swift/Kotlin view skeletons compile-check locally.

## [D-60] M5 strata-prebuild + D-5 SPM-first — RECORDED (M5)

- **Question:** how do we emit native project configuration from specs
  without hardcoding permission data, and which iOS distribution shape
  do we target?
- **D-5 outcome:** SPM-first. `strata-prebuild` generates a
  `Package.swift` skeleton (products/targets land with the Go host in
  M7); the Lynx dev-pod path remains the documented fallback. Rationale
  per RFC §2.1/§5.M5: CocoaPods trunk no longer accepts new podspecs,
  while local dev-pods (Lynx gem) are unaffected.
- **Implemented:** new `crates/strata-prebuild` crate + binary
  (`generate`/`check`). Permissions flow only from spec `@permission`
  annotations (collected from `spec.ir.json`) validated against frozen
  `docs/permissions/` data (perms.json constantValues; id-map table +
  raw iOS doc descriptions; `UIBackgroundModes` → `["fetch"]` from the
  frozen background-fetch row). Outputs merge idempotently into
  `apps/prebuild/` (plist sorted rebuild preserving existing keys;
  manifest textual merge preserving comments/content, validated via
  quick-xml). `strata.config.json` is the machine layer; the valibot
  `strata.config.ts` compiler is future CLI work alongside M6.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`,
  `pnpm check:prebuild`, `pnpm build`, `pnpm typecheck`, `pnpm test`,
  `pnpm check:types`, `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-61] M6 strata-router + strata-cli — RECORDED (M6)

- **Question:** how do we land static routing and a unified CLI without
  runtime route resolution or new runtime surface?
- **Implemented:** `crates/strata-router` compiles `app/` trees to a
  sorted `routes.manifest.json` + typed `strata:routes` declarations
  (`navigate<Path>(path, params?)`, params incl. catch-all `string[]`);
  duplicate paths and malformed segments are hard errors. Bundler
  plugin adapters (rspeedy/Rolldown) remain follow-up JS work — the
  manifest is the contract they compile against.
  `crates/strata-cli` provides `generate` (golden fixtures via
  strata-codegen lib, `--check` drift mode), `migrate` (codemod lift),
  `prebuild` (delegation), `routes`, and `doctor` (Lynx 4.2.x / TS
  ^6.0.3 / Nitro exact-pin checks + baseline cleanliness); `go` is an
  explicit M7 stub. Committed example app under `apps/router-example/`
  dogfoods the routes gate (`pnpm check:routes`, `pnpm doctor`).
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`,
  `pnpm check:prebuild`, `pnpm check:routes`, `pnpm doctor`, `pnpm build`,
  `pnpm typecheck`, `pnpm test`, `pnpm check:types`, `pnpm check:glue`,
  and `pnpm biome ci .` pass.

## [D-62] M4 host-view rendering templates (13/13) — RECORDED (M4)

- **Question:** how do we port the ObjC host-view rendering into the
  generator-keyed templates without falsely claiming parity?
- **Implemented:** per-element Swift templates port the ObjC logic
  (blur CoreImage pipeline over a synthesized source, glass
  visual-effect with runtime UIGlassEffect lookup, checkbox custom
  draw, WKWebView DOM, Metal GL present loop w/ fallback, layer-
  contents image resolution chain, mesh-gradient fallback layer,
  SF Symbol configuration, UIButton toggle, AVPlayer surface,
  AVCaptureSession preview w/ simulator placeholder, styled widget
  card); Kotlin counterparts compile (GradientDrawable/WebView/
  VideoView/custom-draw; camera/GL/symbols minimal pending native
  integration). Generator fixes: UIView prop-collision suffixing
  (`tintColorValue`, `backgroundColorValue`, GL `alphaValue`) and
  Class-C contract skipping. All 13 Swift files pass
  `swiftc -typecheck`; Kotlin compiles against android-37.1.
  Documented divergences live in `migration/views/PORT.md` (blur
  source synthesis, synchronous remote image loads as in ObjC,
  record props as CGPoint, Kotlin camera/GL minimal surfaces).
- **Deferred:** screenshot-diff parity gate (CI simulators),
  Lynx kebab-prop aliasing, Strata Go dual registration (M7). Host
  ObjC views remain the live rendering path until integration.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 79 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test`,
  `pnpm check:types`, `pnpm check:glue`, `pnpm check:prebuild`,
  `pnpm check:routes`, `pnpm doctor`, and `pnpm biome ci .` pass;
  Swift/Kotlin view templates compile-check locally.

## [D-63] M7 Strata Go shell baseline (`strata go`) — RECORDED (M7)

- **Question:** how do we seed the dual-engine Go host from the
  playground StrataHost + nitro-host assets without faking a full
  native project generation?
- **Implemented:** `strata go init/--check` in `strata-cli` generates
  the `apps/go/` baseline: `go.manifest.json` (Lynx 4.2.0 / Nitro
  0.37.2 pins from `audit/PINS.json`, 66 modules + 13 views from spec
  IRs), merged `ios/Info.plist` (CFBundleName scaffold + frozen usage
  descriptions) and `android/AndroidManifest.xml` via the prebuild
  pipeline, SPM-first `Package.swift` skeleton (D-5), and Gradle
  settings with per-module includes. Generation is additive over
  handwritten host sources. `doctor` gained a `go:baseline` check
  (6 checks, all PASS). `apps/go/README.md` documents flows and the
  honest status: full Xcode/Gradle projects, CI release artifacts,
  dual-engine QR dev-server, in-app bench, and panic telemetry are
  M7 integration follow-ups; legacy shells remain runnable via
  `host:ios` / `host:nitro:*`.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`,
  `pnpm check:prebuild`, `pnpm check:routes`, `pnpm check:go`, `pnpm doctor`,
  `pnpm build`, `pnpm typecheck`, `pnpm test`, `pnpm check:types`,
  `pnpm check:glue`, and `pnpm biome ci .` pass.

## [D-64] M8 barometer new module (authoring-cost proof) — RECORDED (M8)

- **Question:** per M8 T8.1/T8.2, which Expo gaps do we close first and
  does the ≤2-authored-files gate hold for a brand-new module?
- **Implemented:** diffed the live Expo SDK 58 list (fetched
  2026-12-11) against our 66; first tranche is the expo-sensors family
  (barometer here; pedometer/magnetometer/light-sensor/device-motion
  following) — portable cores, no legacy twins to port. `barometer`:
  Class-A spec (`@native-package com.strata.barometer`) +
  `crates/strata-m-barometer` (kPa→hPa normalization, hypsometric
  altitude, sanitization) as the only authored files; package,
  bindings, contracts, docs, golden all generated. Native sensor
  shims land at integration time (generated bindings exist now).
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (66 + 80 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1465),
  `pnpm check:types`, `pnpm check:glue`, `pnpm check:prebuild`,
  `pnpm check:routes`, `pnpm check:go`, `pnpm doctor`, `pnpm biome ci .` pass.

## [D-65] M8 pedometer new module — RECORDED (M8)

- **Implemented:** Expo SDK 58 Pedometer surface as Class-A module
  `@strata/pedometer`: spec (`@native-package com.strata.pedometer`,
  Android-only ACTIVITY_RECOGNITION annotations from frozen data) +
  `crates/strata-m-pedometer` (ISO-range step aggregation via shared
  calendar validation, stride distance estimation with defaults/clamps,
  shared contacts permission snapshot). Generated package/bindings/
  contract/docs/golden; registry entry hand-added (generator absent).
  Native sensor shims land at integration time.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (67 + 80 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1489),
  `pnpm check:types`, `pnpm check:glue`, `pnpm check:prebuild`,
  `pnpm check:routes`, `pnpm check:go`, `pnpm doctor`, `pnpm biome ci .` pass.

## [D-66] M8 magnetometer new module — RECORDED (M8)

- **Implemented:** Expo SDK 58 Magnetometer surface as Class-A module
  `@strata/magnetometer`: spec (`@native-package
  com.strata.magnetometer`) + `crates/strata-m-magnetometer`
  (sanitization, Euclidean strength, atan2 heading, shared contacts
  snapshot). Generated package/bindings/contract/docs/golden;
  registry entry hand-added. Native sensor shims land at integration.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (68 + 80 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1511),
  `pnpm check:types`, `pnpm check:glue`, `pnpm check:prebuild`,
  `pnpm check:routes`, `pnpm check:go`, `pnpm doctor`, `pnpm biome ci .` pass.

## [D-67] M8 light-sensor + device-motion new modules (sensor family complete) — RECORDED (M8)

- **Implemented:** Expo SDK 58 LightSensor + DeviceMotion as Class-A
  modules `@strata/light-sensor` / `@strata/device-motion`: specs with
  `@native-package com.strata.lightsensor` / `com.strata.devicemotion`
  + portable cores (`strata-m-light-sensor` lux normalization/buckets;
  `strata-m-device-motion` vector/quaternion/pitch-roll math), shared
  contacts permission snapshots. Generated packages/bindings/
  contracts/docs/golden; registry entries hand-added. Native sensor
  shims land at integration time. This closes the expo-sensors family
  (accelerometer/gyroscope in `sensors`, barometer, pedometer,
  magnetometer, light-sensor, device-motion).
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (71 + 80 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1555),
  `pnpm check:types`, `pnpm check:glue`, `pnpm check:prebuild`,
  `pnpm check:routes`, `pnpm check:go`, `pnpm doctor`, `pnpm biome ci .` pass.

## [D-68] M8 local-notifications scheduling core — RECORDED (M8)

- **Implemented:** Expo SDK 58 notifications scheduling surface as
  Class-A module `@strata/local-notifications`: spec
  (`@native-package com.strata.localnotifications`, Android-only
  POST_NOTIFICATIONS annotation) + `crates/strata-m-local-notifications`
  (trigger parsing for timeInterval/date/daily/weekly/monthly/yearly
  incl. legacy bare-seconds form, UTC next-fire civil-date math,
  scheduling registry, badge state). Push tokens/channels/permission
  prompts stay with `@strata/notifications` + native integration;
  documented UTC-only simplification (shims convert local wall-clock).
  Generated package/bindings/contract/docs/golden; registry entry
  hand-added.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (72 + 80 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1581),
  `pnpm check:types`, `pnpm check:glue`, `pnpm check:prebuild`,
  `pnpm check:routes`, `pnpm check:go`, `pnpm doctor`, `pnpm biome ci .` pass.

## [D-69] M8 audio-recorder new module — RECORDED (M8)

- **Implemented:** Expo SDK 58 expo-audio recorder surface as Class-A
  module `@strata/audio-recorder`: spec (`@native-package
  com.strata.audiorecorder`, RECORD_AUDIO/NSMicrophoneUsageDescription
  annotations from frozen data) + `crates/strata-m-audio-recorder`
  (options validation, idle/recording/paused/stopped machine with
  pause-excluded elapsed, linear↔dBFS metering). Playback stays in
  `@strata/audio`. Generated package/bindings/contract/docs/golden;
  registry entry hand-added. Native recorder shims land at
  integration time.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (72 + 80 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1609),
  `pnpm check:types`, `pnpm check:glue`, `pnpm check:prebuild`,
  `pnpm check:routes`, `pnpm check:go`, `pnpm doctor`, `pnpm biome ci .` pass.

## [D-70] M8 age-range + hinge new modules — RECORDED (M8)

- **Implemented:** Expo SDK 58 AgeRange + Hinge surfaces as Class-A
  modules `@strata/age-range` / `@strata/hinge`: specs
  (`@native-package` per manifest) + portable cores
  (`strata-m-age-range` threshold spacing validation, response
  normalization, threshold checks, fake-signals conflict detection;
  `strata-m-hinge` angle clamping, status parsing, Android
  closed→unknown coercion, derived-status thresholds). Generated
  packages/bindings/contracts/docs/golden; registry entries
  hand-added. Native OS flows land at integration time.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (74 + 80 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test` (1653),
  `pnpm check:types`, `pnpm check:glue`, `pnpm check:prebuild`,
  `pnpm check:routes`, `pnpm check:go`, `pnpm doctor`, `pnpm biome ci .` pass.

## [D-71] M8 thresholds + publish staging (M8 close-out) — RECORDED (M8)

- **Implemented:** Vitest coverage thresholds raised 60/60/60/50 →
  80/80/80/80 after measuring actuals (90.1 statements / 92 branches /
  87.5 functions / 89.7 lines via `pnpm test:cov`). Publish train
  remains staged in `.changeset/release-readiness-bindings.md` (now
  covering all 75 `@strata/*` packages); execution deliberately not
  performed: `npm view @strata/react` returns 404 (package does not
  exist yet) but scope ownership is unverified and publishing needs
  owner credentials. `ship.toml` records milestone scoreboard, gates,
  deferrals, and the launch narrative. Remaining Expo gaps (Maps,
  Widgets, AppIntents — heavy native surfaces) are deferred to the
  post-1.0/native-integration tranche rather than stubbed dishonestly.
- **Gates:** full local suite green incl. `pnpm test:cov` at the new
  thresholds (see ship.toml).

## [D-72] M4 generated per-module React hooks — RECORDED (M4)

- **Implemented:** `strata-codegen` emits `react/<module>.ts` per
  non-view spec: `use<Method>` hooks delegating to `@strata/react`
  `useResource`, importing the facade instance by package name so
  build-time `exports` conditions select the engine (no runtime
  branching). Wiring per package: third rslib entry
  (`dist/react/index.js`), `./react` exports subpath
  (`dist/react/react/<module>.d.ts` declaration mirror),
  tsconfig `include: react` + self-name `paths` mapping for
  declaration emit, `@strata/react` peer+dev deps, biome generated
  overrides. Unit-tested in the generator; golden-gated (75 modules).
  Also fixed latent autolink drift in 5 modules caught by
  `check:codegen` during regeneration (bindings refreshed).
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (75 + 80 golden modules), `pnpm build`, `pnpm typecheck`, `pnpm test`,
  `pnpm check:types`, `pnpm check:glue`, `pnpm check:prebuild`,
  `pnpm check:routes`, `pnpm check:go`, `pnpm doctor`, `pnpm biome ci .` pass.

## [D-73] M5 remainder: valibot config layer + Android .so budgets — RECORDED (M5)

- **Implemented:** `strata.config.ts` defines the valibot schema and
  repo values; `scripts/gen-config.mjs` validates and emits
  `strata.config.json` (the Rust machine layer, unchanged shape);
  `pnpm check:config` drift-gates. `scripts/android-libs.mjs` builds
  all 22 module cores for `aarch64-linux-android` via cargo-ndk
  (verified locally, ~33s incremental) and records per-crate `.so`
  sizes in `bench/android-libs.json` (~456KB floor from static std;
  secure-store largest at ~513KB); `pnpm check:android-libs` fails on
  >10% growth. Build outputs stay gitignored under
  `bench/android-libs/`; only the baseline is committed.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`,
  `pnpm check:prebuild`, `pnpm check:routes`, `pnpm check:go`, `pnpm doctor`,
  `pnpm check:config`, `pnpm check:android-libs`, `pnpm build`,
  `pnpm typecheck`, `pnpm test`, `pnpm check:types`, `pnpm check:glue`,
  and `pnpm biome ci .` pass.

## [D-74] Native integration begins: Android Java twins adapted — RECORDED (M3/M7)

- **Implemented:** the aggregate Android build (`pnpm
  check:native:android`, both Gradle builds) surfaced 56 compile
  errors in 11 legacy Java twins whose signatures predated the
  regenerated autolink specs. Adapted them mechanically:
  Promise-typed methods return `Object` (boxed values/maps), callback
  forms return results directly, image-picker launches return an
  honest pending-integration error map (async result delivery cannot
  be represented by the synchronous generated signature; proxy
  machinery retained), permission requests fire-and-forget returning
  current status, and haptics rewritten to the pilot string API
  against `com.strata.haptics` generated spec. Android gate is green
  locally (BUILD SUCCESSFUL ×2).
- **Deferred:** iOS ObjC twin adaptation + full `check:native:ios`
  verification — no simulator runtime is installed in this
  environment (`xcrun simctl list runtimes` is empty), so the iOS
  build is CI-only; ObjC twins follow the same signature-adaptation
  pattern during the integration tranche with the CI failure loop.
- **Gates:** `pnpm check:native:android` ✅ (new), plus the full
  local suite at the time of recording.

## [D-76] M7 Strata Go full project skeletons — RECORDED (M7)

- **Implemented:** `strata go` now generates the complete app
  skeletons: Android app module (AGP 9.5.0, `com.strata.go`,
  compileSdk 37, merged app manifest, MainActivity stub, wrapper,
  per-module project dirs) — `:app:assembleDebug` verified producing
  `app-debug.apk` locally (AGP 9 built-in Kotlin; no
  kotlin-android plugin) — and iOS Swift sources (manifest constants
  + SPM target anchor) verified with `swiftc -typecheck`. A full
  `.xcodeproj` is deferred to CI (no simulator runtime in this
  environment); SPM-first per D-5 stands. Doctor's `go:baseline`
  check covers the expanded plan automatically.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`,
  `pnpm check:prebuild`, `pnpm check:routes`, `pnpm check:go`, `pnpm doctor`,
  `pnpm build`, `pnpm typecheck`, `pnpm test`, `pnpm check:types`,
  `pnpm check:glue`, `pnpm check:config`, `pnpm check:android-libs`,
  `pnpm biome ci .`, plus `gradlew :app:assembleDebug` and Swift
  typecheck of the generated iOS sources.

## [D-77] M7 Strata Go dev server (QR bundle flows) — RECORDED (M7)

- **Implemented:** new private workspace package `@strata/go-server`
  (Node stdlib http + `qrcode`): serves playground bundles from
  `packages/playground/dist` (basename-only, traversal rejected),
  `/health` + `/manifest` from the generated Go baseline, and QR
  landing pages — Lynx encodes the bundle URL with
  `?fullscreen=true&enable_napi_addon=true` preserved; Nitro encodes
  the Metro origin (NitroUI bundle URLs remain Q-U3-gated, stated on
  the page). `pnpm go:dev` entrypoint prints LAN + localhost URLs.
  Verified by vitest endpoint tests (health/manifest/QR pages/404s)
  and a live smoke run against the real entrypoint.
- **Gates:** full local suite incl. `pnpm check:go`, `pnpm doctor`,
  `pnpm check:codegen`, `pnpm check:prebuild`, `pnpm check:routes`,
  `pnpm check:types`, `pnpm check:glue`, `pnpm check:config`,
  `pnpm check:android-libs`, `pnpm biome ci .` pass.

## [D-78] M7 bench regression gate + in-Go bench endpoint — RECORDED (M7)

- **Implemented:** `apps/bench/run.mjs` gained `--check` mode
  (regenerate to temp, compare vs committed `bench/baseline.json`:
  fail on >20% growth per metric, `main_hop` must stay 0 — the G9
  rule, now executable locally) and its static main-hop scan was
  repaired for the post-migration layout (impls under
  `packages/modules/<m>/glue|ios|android` + nitro reference pkgs;
  skip only when no impl sources exist; missing method in an
  implemented module still fails). All current metrics measure
  *faster* than baseline. `@strata/go-server` gained `GET /bench`
  reporting facade dispatch timings in the dev-server process
  (mock natives; labeled as host-process numbers — on-device numbers
  remain the `apps/bench` CI gate). `pnpm bench:check` wired.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`,
  `pnpm check:prebuild`, `pnpm check:routes`, `pnpm check:go`, `pnpm doctor`,
  `pnpm bench:check`, `pnpm build`, `pnpm typecheck`, `pnpm test`,
  `pnpm check:types`, `pnpm check:glue`, `pnpm check:config`,
  `pnpm check:android-libs`, and `pnpm biome ci .` pass.
  (Regression rule: >20% relative growth with a >1ns/op absolute
  noise floor — sub-nanosecond metrics are timer-noise dominated.)

## [D-79] Native integration: iOS ObjC twins adapted — RECORDED (M3/M7)

- **Implemented:** the same 11 modules adapted on Android in D-74 now
  have iOS twins aligned to the regenerated spec headers: Promise
  methods return `id` (boxed values/dicts), callback forms return
  results directly, image-picker launches return pending-integration
  error dicts (presentation machinery retained), haptics rewritten to
  the pilot string API, plus missing-method completions
  (`manipulateAsync`, `getInitialIntentAsync` already present —
  duplicates from the first pass removed). All 11 files pass
  `clang -fsyntax-only -fobjc-arc` against the iOS 26.4 simulator SDK
  with generated headers (check-glue stub pattern).
- **Deferred:** the full `check:native:ios` xcodebuild — no simulator
  runtime is installed in this environment (platform download
  attempted via `xcodebuild -downloadPlatform iOS`); completion and
  the full host build remain the CI gate. ObjC runtime behavior
  (selector dispatch through generated glue) is therefore verified
  in CI, not claimed here.
- **Gates:** local suite incl. `pnpm check:native:android` (D-74)
  remains green; clang syntax verification for the 11 iOS twins.

## [D-80] Namespace cutover to com.strata.* — RECORDED (M3/M7)

- **Implemented:** every module spec's `@native-package` flipped from
  `com.strata.*` to `com.strata.*` (74 specs; haptics pilot already
  com.strata). Regenerated codegen + autolink artifacts: lynx.lib.json
  names, generated Java specs moved to `com/strata/<pkg>/generated/`
  (old `com/strata/<pkg>/generated/` dirs removed), legacy twin
  imports repointed (64 files; twin Java packages unchanged — JS
  registration names come from `@LynxNativeModule(name=...)`, not the
  Java package). iOS generated header paths unchanged. Golden
  fixtures regenerated (manifests). `pnpm check:native:android`
  BUILD SUCCESSFUL after cutover; full local suite green in the same
  state. The remaining legacy-namespace surface is the twin classes'
  own packages, which retire with the shim-integration tranche.
- **Gates:** `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm check:codegen`
  (75 + 80 golden modules), `pnpm check:native:android`,
  `pnpm build`, `pnpm typecheck`, `pnpm test`, `pnpm check:types`,
  `pnpm check:glue`, `pnpm check:prebuild`, `pnpm check:routes`,
  `pnpm check:go`, `pnpm doctor`, `pnpm biome ci .` pass.

## [D-81] M4 screenshot gate harness + full iOS twin syntax sweep — RECORDED (M4)

- **Implemented:** clang syntax sweep over all 66 legacy iOS twins
  against regenerated spec headers passes (11 adapted in D-79, the
  remaining 55 unchanged-shape). `scripts/screenshot-check.mjs`
  implements the parity gate (runtime guard → host build → simctl
  boot/install/launch/screenshot → stdlib PNG decode + ≤2%
  differing-pixel budget, `--update` recaptures goldens); verified
  locally that it exits 2 with guidance when no simulator runtime is
  installed (no false results). Goldens land on first CI capture;
  `apps/go/screenshots/README.md` documents the flow. The iOS 26.4
  platform download was started in this environment; full host build
  verification follows its completion/CI.
- **Gates:** local suite green at time of recording, including the
  clang sweep and the screenshot guard exit path.

## [D-82] Native-integration pilot: battery Swift/Kotlin shims — RECORDED (M3/M7)

- **Implemented:** first module of the integration tranche. Battery's
  legacy ObjC twin (`BatteryModule.h/.m`) and Java twin deleted;
  authored `ios/src/BatteryModule.swift` (`@objc(BatteryModule)`,
  conforms to generated `BatteryModuleSpec`, adds the previously
  missing `isBatteryOptimizationEnabled` as `false`) and
  `android/.../BatteryModule.kt` (same FQN as the Java twin)
  implement the generated specs with the legacy logic ported 1:1.
  Verified: Swift typechecks against a protocol mirror; aggregate
  Android build (`check:native:android`) green with the Kotlin twin.
  Full iOS host build remains CI-gated pending the simulator runtime
  download. Remaining 74 modules follow this pattern tranche by
  tranche (delete legacy twin, add shims, re-verify both builds).
- **Gates:** `pnpm check:native:android` ✅ (new), plus the full
  local suite at recording time.

## [D-83] Native-integration batch 2: device/network/cellular/constants Swift shims — RECORDED (M3/M7)

- **Implemented:** Swift shims replace the legacy ObjC twins for
  device (utsname machine model, SystemVersion build, year-class
  heuristic), network (getifaddrs IPv4 + SCNetworkReachability state,
  async getters mirroring legacy returns incl. the string-typed
  IP async), cellular (honest unknown values — CoreTelephony is
  deprecated/unlinked in this host, as the ObjC twin documented), and
  constants (environment values, font family names, version dict).
  Android twins already matched generated specs (device was already
  Kotlin) and are unchanged. All four Swift shims pass
  `swiftc -typecheck` against protocol mirrors of the generated
  headers; registration is via `@objc` class names verified against
  `LynxGeneratedLibraryRegistry` NSClassFromString lookup.
- **Gates:** `pnpm check:native:android` green (untouched Android
  side), full local suite green at recording time.

## [D-84] Native-integration batch 3: document-picker/link-preview/sharing/sms Swift shims — RECORDED (M3/M7)

- **Implemented:** Swift shims replace the legacy ObjC stub twins for
  document-picker (empty-result stub until async picker delivery),
  link-preview (best-effort sync summary as legacy), sharing and sms
  (no-op stubs as legacy — presentation lands with integration).
  Registration names preserved via `@objc`; all four typecheck
  against protocol mirrors of the generated headers. Android twins
  already matched generated specs and are unchanged.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android`.

## [D-85] Native-integration batch 4: background-fetch/print/system-ui/task-manager Swift shims — RECORDED (M3/M7)

- **Implemented:** Swift shims replace the legacy ObjC stub twins for
  background-fetch (status 0, no-op register), print (no-op print,
  empty printer record, unavailable), system-ui (black reported,
  setters ignored), and task-manager (empty registry), matching the
  generated specs 1:1 with `@objc` registration names preserved.
  Verified via `swiftc -typecheck` against protocol mirrors; Android
  twins already conformed and are unchanged.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android`.

## [D-86] Native-integration batch 5: updates/intent-launcher/navigation-bar/status-bar Swift shims — RECORDED (M3/M7)

- **Implemented:** Swift shims replace the legacy ObjC stub twins for
  updates (no-remote-config records), intent-launcher (empty
  results), navigation-bar (ignored setters, visible reported), and
  status-bar (ignored setters), matching generated specs 1:1 with
  `@objc` registration names preserved. Verified via
  `swiftc -typecheck` against protocol mirrors; Android twins
  already conformed and are unchanged. The iOS 26.4 platform
  download restarted in the background (first attempt timed out at
  60 min); full host build verification follows its completion.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android`.

## [D-87] Native-integration batch 6: receive-sharing/video-thumbnails/web-browser/image-manipulator/linking Swift shims — RECORDED (M3/M7)

- **Implemented:** Swift shims replace the legacy ObjC stub twins for
  receive-sharing (shared-defaults intent read, no listener events),
  video-thumbnails (empty result, unavailable), web-browser
  (available, empty initial URL), image-manipulator
  (pending-integration error record), and linking (empty initial
  URL, cannot-open, no-op open), matching generated specs 1:1 with
  `@objc` registration names preserved. Verified via
  `swiftc -typecheck` against protocol mirrors; Android twins
  already conformed and are unchanged. The iOS 26.4 platform
  download retry is still in flight; full host build verification
  follows its completion.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android`.

## [D-88] Native-integration batch 7: appearance/music-library/background-task/video/image Swift shims — RECORDED (M3/M7)

- **Implemented:** Swift shims replace the legacy ObjC twins for
  appearance (system trait scheme, no-op setter), music-library
  (empty lists, undetermined permissions), background-task
  (unavailable, empty status), video (stub status, no-op controls),
  and image (zero cache, no prefetch), matching generated specs 1:1
  with `@objc` registration names preserved. Verified via
  `swiftc -typecheck` against protocol mirrors; Android twins
  already conformed and are unchanged. The iOS 26.4 platform
  download retry is still in flight.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android`.

## [D-89] Native-integration batch 8: splash-screen/speech/audio/store-review/live-photo/health Swift shims — RECORDED (M3/M7)

- **Implemented:** Swift shims replace the legacy ObjC twins for
  splash-screen (already-hidden resolutions), speech (live
  AVSpeechSynthesisVoice list, never speaking), audio (stub
  status/no-op controls), store-review (scene-based
  `requestReview(in:)` replacing the deprecated pre-scene call;
  nil-equivalent `NSNull` return as legacy), live-photo
  (availability, extension sniff, picker-required record), and
  health (unavailable stubs), matching generated specs 1:1 with
  `@objc` registration names preserved. Verified via
  `swiftc -typecheck -warnings-as-errors` against protocol mirrors; Android
  twins already conformed and are unchanged. The iOS 26.4
  platform download retry is still in flight.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android`.

## [D-90] Native-integration batch 9: sqlite/keep-awake/quick-actions/clipboard/network-addons/screen-capture/font Swift shims — RECORDED (M3/M7)

- **Implemented:** Swift shims replace the legacy ObjC twins for
  sqlite (in-memory demo table, INSERT/CREATE/SELECT roundtrip),
  keep-awake (idle-timer toggle), quick-actions (shortcutItems
  read/write, shared-defaults initial action), clipboard
  (general pasteboard), network-addons (placeholder certificate
  info, non-empty interceptor check), screen-capture (available/
  granted stubs), and font (loaded-name set, identity processing),
  matching generated specs 1:1 with `@objc` registration names
  preserved and module state retained where the legacy twin had
  it. Verified via `swiftc -typecheck -warnings-as-errors`
  against protocol mirrors; Android twins already conformed and
  are unchanged. The iOS 26.4 platform download retry is still
  in flight.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android`.

## [D-91] Native-integration batch 10: auth-session/app-integrity/media-library/calendar/contacts/mail-composer/haptics Swift shims — RECORDED (M3/M7)

- **Implemented:** Swift shims replace the legacy ObjC twins for
  auth-session (reversed bundle-id redirect scheme, browser
  discovery record), app-integrity (honest DeviceCheck
  pending-integration record, code-hash explanation), media-library
  (PHPhotoLibrary status/albums/assets; pre-iOS-14 status reads
  undetermined because the access-level APIs are deprecated
  upstream), calendar (EventKit listing, stub events/permissions),
  contacts (CNContactStore status/counts), mail-composer (mailto
  availability and compose URL — now registered, as the generated
  spec requires), and haptics (pilot ObjC twin ported to Swift).
  All match generated specs with `@objc` registration names
  preserved. Verified via `swiftc -typecheck -warnings-as-errors`
  against protocol mirrors; Android twins already conformed and
  are unchanged. The iOS 26.4 platform download retry is still
  in flight.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android`.

## [D-92] Native-integration batch 11: tracking-transparency/asset/env-info/application/location/brightness Swift shims — RECORDED (M3/M7)

- **Implemented:** Swift shims replace the legacy ObjC twins for
  tracking-transparency (semaphore-blocked ATT request as legacy),
  asset (filesystem info/`file://` URIs), env-info (compile-time
  simulator detection via `targetEnvironment`, executable-mtime
  install time), application (info-plist values, Documents
  install time; spec-completing `androidId`="" and
  `getLastUpdateTime`=install time on iOS), location
  (CLLocationManager status/fix sentinel), and brightness
  (UIScreen brightness, manual-mode reporting), matching generated
  specs with `@objc` registration names preserved. Verified via
  `swiftc -typecheck -warnings-as-errors` against protocol
  mirrors; Android twins already conformed and are unchanged.
  The iOS 26.4 platform download retry is still in flight.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android`.

## [D-93] Native-integration batch 12: standard-web-crypto/notifications/apple-authentication/secure-store/sensors/crypto Swift shims — RECORDED (M3/M7)

- **Implemented:** Swift shims replace the legacy ObjC twins for
  standard-web-crypto (tolerant algorithm selection, SecRandom hex
  via CryptoKit), notifications (semaphore-bounded settings
  readback, badge, empty push-token placeholder), apple-authentication
  (honest async-pending records; dead delegate machinery dropped
  since no flow is started), secure-store (Keychain generic
  passwords; legacy `com.strata.securestore` service string kept
  deliberately so existing stored items remain reachable), sensors
  (one-shot CoreMotion samples), and crypto (exact-name digests,
  HEX/BASE64, bounded random bytes, UUIDs), matching generated
  specs with `@objc` registration names preserved. Verified via
  `swiftc -typecheck -warnings-as-errors` against protocol
  mirrors; Android twins already conformed and are unchanged.
  The iOS 26.4 platform download retry is still in flight.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android`.

## [D-94] Native-integration batch 13: localization/screen-orientation/blob/local-authentication/file-system/camera/image-picker Swift shims — RECORDED (M3/M7)

- **Implemented:** the last seven legacy ObjC twins replaced by
  Swift shims: localization (NSLocale entries via bridged object
  values, BCP-47 calendar map), screen-orientation (scene-first
  orientation, iOS 16 geometry-preferences lock with legacy KVC
  fallback), blob (in-memory base64 store, clamped slices),
  local-authentication (LAContext evaluability; authenticate
  starts evaluation but returns the pending record as adapted
  legacy did), file-system (sandboxed Documents operations),
  camera (AVFoundation session/torch/still capture; device
  discovery via the modern DiscoverySession instead of the
  deprecated devices(for:)), and image-picker (permission
  readbacks/requests ported; dead picker-presentation machinery
  dropped since launches return pending-integration records).
  All match generated specs with `@objc` registration names
  preserved. Verified via `swiftc -typecheck -warnings-as-errors`
  against protocol mirrors. **Zero hand-written ObjC twins remain
  in the tree.** Android twins already conformed and are
  unchanged. The iOS 26.4 platform download retry is still in
  flight; the full host build remains the CI completion gate.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android`.

## [D-95] Native-integration batch 14: M8 modules' authored Swift shims — RECORDED (M3/M7)

- **Implemented:** the nine M8 modules, which previously had
  spec+Rust core+facade but no native twin on either platform,
  now have authored iOS Swift shims conforming to their generated
  specs: barometer/device-motion/magnetometer (real
  CMAltimeter/CMMotionManager availability, granted permissions,
  listener no-ops pending the event bridge), pedometer
  (CMPedometer availability, semaphore-bounded step query,
  real authorization snapshot), light-sensor and hinge (honestly
  unavailable — no iOS APIs), age-range (honestly unavailable
  records; fake signals retained in memory only), audio-recorder
  (AVAudioRecorder temp-file recording, permission readback/
  fire-and-forget request), and local-notifications
  (UNUserNotificationCenter scheduling from the JSON request
  string, pending-request listing, badge get/set). All 75
  modules now have a Swift iOS shim and zero hand-written ObjC
  remains. Android Kotlin twins and host autolink registration
  for the M8 set are explicitly deferred (unregistered in the
  host today on both platforms; wiring them is a separate
  tranche). Verified via `swiftc -typecheck -warnings-as-errors`
  against protocol mirrors. The iOS 26.4 platform download retry
  is still in flight; the full host build remains the CI gate.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android`.

## [D-96] Full iOS host build green + screenshot golden — RECORDED (M3/M7)

- **Implemented:** with the iOS 26.4 simulator runtime installed,
  `pnpm check:native:ios` builds the full StrataHost workspace
  successfully (BUILD SUCCEEDED + verify-ios-build OK) — the first
  complete verification of the Swift-shim tranche on iOS. Getting
  there required, beyond the shim ports themselves: (1) surgical
  regeneration of the committed Pods projects (offline `pod install`
  cannot reach cdn.cocoapods.org from this environment via Ruby —
  curl works, Ruby TCP times out; an online `pod install`
  supersedes the surgery), adding `.swift` refs, removing deleted
  header refs/umbrella imports, and adding
  `-l"swiftCompatibility56"` to the aggregate xcconfigs;
  (2) `LynxModule` protocol witnesses in every Swift shim
  (`name`, `methodLookup` with selectors generated from the spec
  headers, `init(param:)`, `init()`); (3) iOS 12 deployment-target
  guards (CryptoKit, UIWindowScene, CLLocationManager status,
  PHLimited, rigid/soft haptics) and Foundation-renamed-API
  collisions (file-system read/write) surfaced only by the real
  build at deployment target 12. The screenshot gate captured its
  golden (`apps/go/screenshots/host-launch.png`, verified visually
  as the rendered host showcase) and compare mode passes at
  0.63% differing pixels (budget 2%). The download-retry note in
  D-95 is superseded: the runtime is installed.
- **Gates:** `pnpm check:native:ios` ✅, `pnpm check:native:android`
  ✅ (after installing the room-empty `platforms;android-37.0`
  SDK component), `pnpm check:screenshots` ✅, plus the full local
  suite at recording time.

## [D-97] Native-integration batch 15: M8 Android Kotlin twins — RECORDED (M3/M7)

- **Implemented:** Kotlin twins for the nine M8 modules mirroring
  the Swift shims: barometer/device-motion/magnetometer/
  light-sensor (real `SensorManager` availability; Android
  exposes `TYPE_LIGHT`, unlike iOS), pedometer
  (`TYPE_STEP_COUNTER` listener snapshot — Android has no
  historical range query, documented in code), hinge and
  age-range (honestly unavailable), audio-recorder
  (`MediaRecorder` AAC to cache, permission snapshot), and
  local-notifications (`NotificationManager` channel + immediate
  notify, `AlarmManager` inexact alarms to a dynamically
  registered receiver for future triggers, JSON request parsing;
  badge get/set honestly 0/false — no launcher-badge API).
  Bridge maps use `com.lynx.jsbridge.Arguments`/`WritableMap` as
  the legacy Java twins do. Verified by
  `pnpm check:native:android` (BUILD SUCCESSFUL ×2), which
  compiles every module's Android sources. Remaining follow-up,
  unchanged: registering the M8 set in the host apps (apps/go
  android module placeholders + iOS autolink/`pod install`) —
  the twins exist on both platforms now, the wiring does not.
- **Gates:** full local suite green at recording time incl.
  `pnpm check:native:android` and `pnpm check:native:ios`.

## [D-98] M8 iOS registration via autolink scanner markers — RECORDED (M3/M7)

- **Implemented:** a fresh `pod install` initially produced an
  empty registry: cocoapods-lynx-library 4.2.0 scans sources with
  the ObjC-text regex `@LynxNativeModule("Name") @interface Class`,
  which Swift classes never emit. Each Swift shim now carries the
  declaration as an explicit scanner marker comment (documented
  as such in-file), the nine M8 packages are linked into the
  playground workspace (`workspace:*` deps), and `pod install`
  registers 75/75 modules with pristine plugin-generated Pods
  projects — `pnpm check:native:ios` BUILD SUCCEEDED on them and
  screenshot parity holds (0.72% differ). This supersedes the
  D-96 local Pods surgery. Android host registration remains
  deferred with the full Strata Go host (apps/go is a skeleton
  with empty dependencies by design; twins are compile-verified
  by `check:native:android`).
- **Gates:** `pod install` ✅, `pnpm check:native:ios` ✅,
  `pnpm check:screenshots` ✅ (0.72% ≤ 2%), full local suite at
  recording time.

## [D-99] Strata Go full Android host — RECORDED (M7)

- **Implemented:** the `strata go` generator now emits a complete
  Android host: per-module `build.gradle.kts` (namespace from the
  spec IR `native_package`, sourceSets into each package's
  `android/src/main/java`, Lynx 4.2.0 + androidx + yearclass deps
  mirroring the compile gate), app dependencies on all 75 module
  projects, a `StrataModuleRegistry` generated by scanning module
  sources for `@LynxNativeModule` twins (fails loudly when a
  module has none — which caught splash-screen's stray legacy
  twin, replaced with a conforming Kotlin twin under
  `src/main/java`), a `StrataGoApplication` preparing `LynxEnv`
  (native loader, our HTTP `AbsTemplateProvider`,
  `BuiltInBehavior()`), INTERNET permission + launcher activity
  in the merged manifest, and a `LynxView` MainActivity that
  registers all modules and loads
  `bundles/hostshowcase.lynx.bundle` from the go dev server
  (`lynx_url` intent extra overrides). Verified end-to-end:
  `:app:assembleDebug` BUILD SUCCESSFUL (46.7 MB APK, Lynx native
  libs bundled); on the API 36 emulator the app installs,
  launches, fetches the 164410-byte bundle, and renders the
  showcase with live JS counts. Custom `strata-*` element
  behaviors (Class-C views) are not registered in the Go host —
  those cards render empty frames; core UI and modules work.
  The iOS Go host remains an SPM manifest shell (D-5): Lynx has
  no first-party SPM distribution, so a full iOS Go app needs a
  generated Xcode/CocoaPods project (separate generator work);
  the playground iOS host is the working reference.
- **Gates:** `pnpm check:go` clean, `cargo test -p strata-cli`
  ✅, `:app:assembleDebug` ✅ + emulator launch/render ✅, full
  local suite at recording time.

## [D-100] Go host completion: Android view behaviors + full iOS host — RECORDED (M7)

- **Implemented:** (1) Android: the generator scans the 13
  Class-C view IRs/templates and emits `StrataViewBehaviors.kt`
  — a `Behavior` + `LynxUI` wrapper per element (legacy element
  names from the iOS host's `LYNX_LAZY_REGISTER_UI` macros) with
  `@LynxProp(name=…)` setters converting ReadableArray/Map to the
  template vars — registered in MainActivity; template sources
  join the app sourceSets. Emulator-verified: gradient, blur,
  dom, symbols, checkbox, mesh-gradient, glass, and button all
  render content (video shows the template's own error dialog
  for its sample source). (2) iOS: the generator transforms the
  playground host template into a full CocoaPods app under
  `apps/go/ios` (Podfile, StrataGo.xcodeproj/xcworkspace, app
  sources with the 13 UI classes, bundle id com.strata.go),
  copies binary assets (showcase bundle, sample.mp4, xcassets)
  during the write phase, and emits `apps/go/package.json`
  linking all 75 `@strata/*` packages so autolink discovery
  finds them. Verified: `pod install` registers 75/75,
  `xcodebuild` BUILD SUCCEEDED, simulator launch renders the
  showcase identically to the playground host. (3) CI: main is
  red since 2026-11-24 on a pre-migration biome error; feat/strata
  triggers CI only via PR (by workflow design) — local suite is
  the gate until then. Publish remains blocked on @strata scope
  credentials (E401/404 verified).
- **Gates:** `pnpm check:go` clean, cargo tests ✅, Android
  emulator render ✅, iOS Go build + simulator render ✅, full
  local suite at recording time.

## [D-101] Tooling: Biome → oxlint 1.97.0 + oxfmt 0.82.0 — RECORDED

- **Implemented:** `@biomejs/biome` ^2.6.8 replaced by
  `oxlint@^1.97.0` + `oxfmt@^0.82.0` (latest at migration time).
  `.oxlintrc.json` mirrors the Biome ruleset (recommended-equivalent
  defaults, `typescript/no-explicit-any` off for module sources
  and views, unused-vars off for view templates, empty-file off
  for the intentional router-example fixtures; generated/dist/
  golden/audit exclusions carried over). `.oxfmtrc.json` mirrors
  the formatter (single quotes, semicolons, trailing commas all,
  width 80; generated dirs and formatter-disabled paths carried
  over from biome.json overrides). All 78 per-package `check`
  scripts now run `oxlint --deny-warnings . && oxfmt --check .`;
  root gains `lint`/`format`/`format:check`; AGENTS.md command
  table updated. One-time `oxfmt` sweep reformatted 93 files
  (mostly package.json array collapsing + yaml quote style);
  two lint warnings fixed in code (`scripts/audit.ts` endsWith,
  useless spread fallback in a migrate script). `biome.json`
  deleted. Turbo `pnpm check` (78 tasks) green.
- **Gates:** `pnpm lint && pnpm format:check` ✅, `pnpm check`
  (turbo, 78) ✅, build/typecheck/1659 tests/check:codegen/
  check:licenses/check:go/module audit all green at recording.

## [D-102] Nitro tranche: all 75 modules implemented for the RN host — RECORDED (M7)

- **Implemented:** `scripts/gen-nitro-packages.mjs` generates a
  Nitro package per remaining module: nitrogen specs (from the
  codegen `.nitro.ts`), podspec/build files from the haptics
  template, and hybrid Swift/Kotlin classes that delegate to the
  module's existing Lynx twin bodies transplanted with Lynx
  conformance stripped (witnesses, `@LynxMethod`, `JavaOnlyMap/
  Array`, `Callback`, `sendGlobalEvent` neutralizations,
  constructor-to-Context conversion, FQN `LynxContext` handling).
  Hybrid signatures and Variant types are parsed from the
  nitrogen-generated specs; return/param conversions are
  type-directed (Bool/Double/String/Map/Array scalars and
  null-unions). Two generator-level fixes landed: strata-codegen
  drops `Promise` for `Record[]` returns (nitrogen 0.37.2 emits
  a broken C++ bridge for `Promise<Record[]>`; goldens
  regenerated), and the network twin's reachability flags use
  raw-value form to compile under both pod contexts. The RN
  host `App.tsx` is generated: boot check (haptics+secure-store)
  plus a 75-row probe list (each row calls a safe no-arg method).
  Verified: iOS Release BUILD SUCCEEDED with 163 pods and the
  showcase rendering on the iPhone 17 simulator (boot:true);
  Android `:app:assembleRelease` BUILD SUCCESSFUL (40.8 MB APK)
  with the same list rendering on the API 36 emulator and a live
  probe returning `"light"` for appearance. The generator
  self-formats its JS/TS/JSON output via oxfmt.
- **Gates:** iOS Nitro Release build ✅ + simulator render ✅,
  Android assembleRelease ✅ + emulator render/probe ✅, cargo
  fmt/clippy/test ✅, `pnpm check:codegen` ✅, oxlint/oxfmt ✅,
  full JS suite at recording time.

## [D-103] Repository renamed to Strata; dependencies moved to latest stable

- **Rename:** GitHub `elcoosp/lynxpo` → `elcoosp/strata`; checkout moved to
  `~/Documents/Repos/strata`. All tracked names were scrubbed: 302 paths
  (`com/lynxpo` Java/Kotlin packages, `LynxpoMods*` podspecs, `LynxpoHost` →
  `StrataHost`, `lynxpo.code-workspace`) and every tracked text occurrence of
  `lynxpo`/`Lynxpo`/`LynxPo` (`@lynxpo/*` → `@strata/*`, `com.lynxpo.*` →
  `com.strata.*`). `git grep -i lynxpo` is empty. pnpm and Podfile lockfiles
  were regenerated from clean installs.
- **Dependencies:** pnpm, Cargo, the Gradle version catalog and GitHub Actions
  are on latest stable. Two pins are deliberate: TypeScript stays `6.0.3`
  (rspeedy 0.19.5 peers `5.1.6 - 6.0.x`; TS 7 removed `ScriptTarget`/
  `createScanner`), and the Lynx engine family stays `4.2.0` (invariant 8).
  `pnpm-workspace.yaml` overrides `css-what` and `domutils`; `pnpm audit
  --prod` reports zero vulnerabilities.
- **Android:** AGP 9.5.3, Gradle 9.9.4, platform `android-37.2`. Minor SDKs use
  `compileSdk { version = release(37) { minorApiLevel = 2 } }`.
  `check:native:android` ✅. The JNI bridge migrated to `EnvUnowned` /
  `with_env_no_catch` for jni 0.22; `check:native:rust` passes Swift and JNI
  smoke tests on device/simulator.
- **iOS:** clean `pod install` for all three host projects; `check:native:ios`
  ✅ (`StrataHost.app`, 174755-byte bundle). The network twin now passes typed
  `SCNetworkReachabilityFlags`; the raw `UInt32` form from D-102 no longer
  compiles under Xcode 26.4.
- **Size budget:** `bench/android-libs.json` re-recorded. `strata-m-secure-store`
  grew to 736424 B because of the AES-GCM 0.11 major (the `rand` dependency was
  replaced by `getrandom` to avoid the heavier RNG stack); all other cores are
  flat or smaller.
- **Gates:** build ✅, typecheck 77/77 ✅, vitest 1659 ✅, codegen 75 ✅,
  oxlint/oxfmt ✅, cargo fmt/clippy/test ✅, module audit ✅,
  config/prebuild/routes/bench/android-libs ✅.

## [D-104] Codebase audit: crypto advisory, native bridges and host tooling fixed

- **Crypto advisory:** `cargo audit` flagged RUSTSEC-2026-0385 (`ctutils`
  0.4.2, non-constant-time mask generation, pulled by AES-GCM). `ctutils`
  is now 0.4.4; `cargo audit` and `cargo deny check advisories` are clean.
- **JNI:** `strata-m-secure-store` migrated to jni 0.22's `EnvUnowned` /
  `with_env_no_catch` API; Android-target clippy and the on-device JNI smoke
  test pass.
- **Nitro host tooling:** Babel 8 broke React Native's Jest transform, so
  `@babel/core`, `@babel/preset-env` and `@babel/runtime` are pinned to the
  latest 7.x in `apps/nitro-host`; ESLint is pinned to 9.39.5 because the RN
  plugins do not support ESLint 10, and the lint script sets
  `ESLINT_USE_FLAT_CONFIG=false` for the existing `.eslintrc.js`. Jest
  transforms node_modules under pnpm's layout and mocks the native
  `react-native-nitro-modules` hybrid objects. `apps/nitro-host` lint and
  test pass.
- **Dependency policy:** added `deny.toml` (advisories, an allow-list of the
  licenses actually present, default registry/source bans). `cargo deny check`
  passes advisories/bans/licenses/sources. The one remaining peer warning
  (`@rslib/core@0.5.5` nested under `@elcoosp-configs/rslib` wants TypeScript
  ^5) is accepted: the root build/typecheck pass with TS 6.0.3 and forcing
  rslib 1.x into that config package is unsafe.
- **Security review:** no secrets or private keys in the tree; no `eval`,
  dynamic `Function`, `innerHTML` or shell interpolation; the Go dev server
  uses basename-only bundle paths and escapes every interpolated HTML field;
  workflows use no `pull_request_target` or untrusted event interpolation.
  Unsafe code is confined to `strata-ffi`, the secure-store C/JNI boundary and
  the bench harness, all reviewed.
- **Panics:** no production `unwrap`/`expect`/`panic!`/`todo!` outside tests;
  every C/JNI entry point runs inside `strata_ffi::guard` except the pure free
  functions.
- **Performance:** `pnpm bench:baseline` re-run: static main-hop count 0 and
  all measured FFI/core operations improved versus the old baseline.
- **Gates:** build/typecheck/vitest/codegen ✅, oxlint/oxfmt ✅, cargo
  fmt/clippy/test ✅, `cargo deny check` ✅, `pnpm audit --prod` 0 ✅,
  native Android/iOS/JNI+Swift smoke ✅.

## [D-105] Lynx engine and PrimJS upgraded to 4.3.0

- **Decision:** the engine family moved from Lynx 4.2.0 / PrimJS 4.2.1 to
  **4.3.0** across Maven, CocoaPods, the Gradle version catalog, all 75 Go
  module builds, `audit/PINS.json`, the Go-host generator and the docs. This
  record is required by invariant 8; the alignment rule is now **4.3.x**.
- **Evidence:** Maven `org.lynxsdk.lynx:lynx` 4.3.0 and CocoaPods
  Lynx/LynxBase/LynxServiceAPI/PrimJS 4.3.0 are published. `pod install`
  updated all three host projects; `check:native:ios` **BUILD SUCCEEDED**;
  `check:native:android` and the full Strata Go `:app:assembleDebug`
  (1337 tasks) **BUILD SUCCESSFUL**; `pnpm doctor`, `check:go`, build,
  typecheck, 1659 vitest tests, codegen, oxlint/oxfmt and the cargo
  fmt/clippy/test gates pass.
- **Fixed on the way:** the Go-host generator produced `StrataGoGo`
  (`StrataHost` -> `StrataGo` -> `StrataGo`); a sentinel now makes the
  rename single-pass, and the pin check accepts `4.3.x`.
- **Follow-up:** the prebuilt LynxExplorer must also be 4.3.0 to keep the
  Explorer / pods / Maven minor aligned (README).
