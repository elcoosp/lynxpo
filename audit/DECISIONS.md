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
  `elcoosp/lynxpo` and all work happens on branch `feat/strata`.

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
    and `verify-ios-build: LynxpoHost.app OK`.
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
  Kotlin delegates to the same package-private `SecureStoreStore`.
- **Honest limit:** compile/type proof only. Real Keychain/Keystore runtime
  linkage and host registration (pods/Gradle, T1.5) remain pending, as does an
  on-device secure-store round-trip test.
