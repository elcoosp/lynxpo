# M0 — Ground-truth answers (`audit/ANSWERS.md`)

> Every answer below is cited to `file:line` in this clone at commit `fd03327`
> (branch `feat/strata`) or to a pinned upstream source. Anything that could not
> be verified in-sandbox is marked **BLOCKED** with the exact follow-up file/URL.
>
> Baseline scoreboard recorded by running the real gates (2026-12-04):
> build **67/67**, typecheck **68/68**, tests **843/843**, codegen **66/66**.
> Native (Xcode/Gradle) gates are CI-only and were not run in this sandbox.

---

## Q-L1 — Binding transport per platform (DECISIVE)

**Answer: today's modules are classic Lynx native modules, NOT Node-API addons.**
The Node-API path exists in the official toolchain but is currently unused.

### iOS = Objective-C `LynxModule` (classic module protocol)

- `packages/modules/haptics/ios/src/HapticsModule.h:6` imports `<Lynx/LynxModule.h>`.
- `HapticsModule.h:13-14`:
  `@LynxNativeModule("HapticsModule") @interface HapticsModule : NSObject <HapticsModuleSpec>`.
- `HapticsModule.m:51` exports `+ methodLookup` mapping JS names → selectors.
- The generated spec is a plain ObjC protocol:
  `ios/src/generated/HapticsModuleSpec.h` (`@protocol HapticsModuleSpec <LynxModule>`).
- The host registers modules by class name, not via NAPI:
  `packages/playground/src/host/generated/lynx-library/LynxGeneratedLibraryRegistry.m:13`
  (`[config registerModule:NSClassFromString(@"HapticsModule") withName:@"HapticsModule"]`).
- **The NAPI-addon hook is generated but empty**:
  `LynxGeneratedNodeAPIAddonUse.mm:9-11` → `void LynxGeneratedNodeAPIAddonUse(void) { }`.
  So `?enable_napi_addon=true` currently does nothing for these 66 modules.

### Android = Java `LynxContextModule` subclass with `@LynxMethod`

- Generated base: `packages/modules/haptics/android/src/main/java/com/lynxpo/haptics/generated/HapticsModuleSpec.java:9`
  (`public abstract class HapticsModuleSpec extends LynxContextModule`), methods annotated
  `@LynxMethod` (lines 14, 17, 20).
- Concrete runtime: `.../HapticsModule.java:28-29`
  (`@LynxNativeModule(name = "HapticsModule") public class HapticsModule extends HapticsModuleSpec`),
  with `@LynxMethod` overloads (e.g. line 46) and `Promise`-based async overloads.
- Object-valued return types (e.g. `impactAsync` returns `Object`) — confirming the
  "Fix Java async methods to return Object" commit is the live convention.

### JS facade transport

- `packages/modules/haptics/src/index.ts:6` calls `NativeModules.HapticsModule?.impactAsync?.(style)`.
- `src/generated/HapticsModule.ts` (autolink-codegen) exposes a `Proxy` that resolves
  `NativeModules[<ADDON_NAME>]`, with a `getNapiLoader()` fallback that is currently unused.

### Toolchain capability (upstream, pinned)

`@lynx-js/autolink-codegen@0.6.0` supports **two** declaration kinds (npm readme):
- `types/platform-native-module.d.ts` → platform specs (ObjC/Java/Harmony) — **what we use today**.
- `types/napi-native-module.d.ts` → shared Node-API addon registered with
  `napi_module_register`, exposed through the generated `NativeModules` shim.

**Consequence for Strata:** The Rust binding path is **not** blocked on NAPI. We can
ship Rust behind the proven classic-module wrappers (F1: generated ObjC `LynxModule` /
Java `LynxContextModule` that call C-ABI/JNI), and optionally add a NAPI addon later
using the officially supported `types/napi-native-module.d.ts` route. This de-risks R1
substantially: the S1 spike is now "is the NAPI route *better*", not "does *any* Rust
path exist".

---

## Q-L3 — Thread on which module methods run

**Partially verified (repo-grounded); full engine-source confirmation BLOCKED.**

- Classic Lynx module calls are synchronous JSI calls: the ObjC `methodLookup`/Java
  `@LynxMethod` surface returns values directly (`HapticsModule.m:17`, Java `HapticsModule.java:46`).
  This matches RFC correction **C3**: synchronous on the JS thread, not the UI thread.
- UIKit feedback generators are invoked inline in `HapticsModule.m:17` — a latent
  main-thread hazard that the spec's `@thread main` generated hop is designed to make
  explicit (Class B shim fix).
- `CameraModule.m:29` creates a dedicated serial `dispatch_queue`
  (`lynxpo.camera.queue`) and performs `AVCaptureSession` work there
  (`startRunning` at lines 84, 108); UIKit-facing work stays on the main thread.
- **BLOCKED:** exact per-platform thread of the Lynx module manager requires the engine
  source at Lynx 4.2.0 (`lynx-family/lynx`). Follow-up file to open next:
  the `LynxModuleManager` / JSBridge dispatcher in the pinned 4.2.0 tag. Not present in
  this repo. This does **not** block M1 because we generate explicit `@thread` hops and
  assert them with counters regardless of the default.

---

## Q-L4 — Element (custom view) registration

**iOS** — `LYNX_LAZY_REGISTER_UI("<tag>")` + `LynxUI` subclasses + `LYNX_PROP_SETTER`:
- `packages/playground/src/host/LynxpoHost/LynxpoLinearGradient.m:90`
  (`LYNX_LAZY_REGISTER_UI("linear-gradient")`).
- Base class/declaration: `LynxpoLinearGradient.h` (`@interface LynxpoLinearGradient : LynxUI <UIView *>`).
- Prop setters: `LynxpoLinearGradient.m` (`LYNX_PROP_SETTER("colors", …)` etc.).

**Android** — `Behavior` registration into `LynxEnv` + `LynxpoUI<T>` base:
- `packages/core/core-kt/lib/src/main/kotlin/lynxpo/core/LynxpoApp.kt:56`
  (`LynxEnv.inst().addBehavior(object : Behavior(name) { override fun createUI(...) })`).
- Base class + event emitter: `LynxpoUI.kt` (`abstract class LynxpoUI<T : View> : LynxUI<T>`).
- NOTE: the concrete Android view classes are **not in this repo**; only the base
  classes and registration framework are. The 13 concrete views audited here are the
  iOS implementations. This is a real gap for M4/W3 and must be resolved when the
  Android host is generated.

**The 13 registered host view tags** (from `audit/modules.json.summary.hostViews.tags`):
`linear-gradient`, `lynxpo-blur`, `lynxpo-camera`, `lynxpo-checkbox`, `lynxpo-dom`,
`lynxpo-gl`, `lynxpo-glass-effect`, `lynxpo-image`, `lynxpo-mesh-gradient`,
`lynxpo-symbols`, `lynxpo-ui-button`, `lynxpo-video`, `lynxpo-widget-card`.

---

## Q-3 (from §1.1) — Java vs Kotlin reality

- **130** `.java` files vs **56** `.kt` files under `packages/modules` (excluding node_modules).
- The **runtime** Android implementations are **Java** (e.g.
  `haptics/android/src/main/java/com/lynxpo/haptics/HapticsModule.java`).
- The `android/*.kt` files are **stale scaffolds**, not compiled runtime code:
  - `packages/modules/haptics/android/HapticsModule.kt:1` → `package com.lynx.explorer.modules`
    (different package from the Java runtime `com.lynxpo.haptics`).
  - `packages/modules/camera/android/CameraModule.kt:19` → `throw NotImplementedError()`.
- Kotlin's 11.2% share is dominated by these scaffolds plus `packages/core/core-kt`.
  **Codemod rule:** treat Java as the Android source of truth; ignore/delete the
  `android/*.kt` scaffolds unless a module genuinely uses them.

---

## Q-N1 — Nitro current version, lifecycle, threading

- **Version (verified via npm registry, 2026-12-04):** `react-native-nitro-modules@0.37.2`,
  `nitrogen@0.37.2` (dist-tag `latest`, `time.modified 2026-11-27`).
  (RFC §2.1's "v0.19.0 dropped hybridContext" is historical; we pin **0.37.2**.)
- Specs are TS interfaces/classes extending `HybridObject<{ ios, android }>`; nitrogen
  generates Swift protocols / Kotlin abstract bases; implement in Swift/Kotlin.
- Registration via `HybridObjectRegistry`; in RN that is called from `*Package.kt`
  `.initializeNative()`; non-RN hosts must call `.initializeNative()` manually
  (nitro.margelo.com/docs/nitro-modules).
- `nitro.json` keys: `cxxNamespace`, `ios.iosModuleName`, `android.androidNamespace`,
  `android.androidCxxLibName`, `autolinking`, `ignorePaths`
  (nitro.margelo.com/docs/configuration-nitro-json).
- Minimum requirements: RN ≥0.75, Xcode ≥16.4, Swift ≥5.9; Android compileSdk ≥34, NDK ≥27.
- **Threading:** docs confirm JSI calls are synchronous; main-thread OS work must be
  dispatched explicitly (RFC C3). ArrayBuffer/perf API specifics: **BLOCKED** — read
  `packages/react-native-nitro-modules` at tag `v0.37.2` next. Not blocking M1.

## Q-N2 — NitroUI autolinking / module registration

- NitroUI uses **Nitro v1** ("`nitro-core` provides the native runtime and TypeScript types;
  Nitrogen reads your `.nitro.ts` spec"; CLI runs matching Nitrogen during
  `nitro-ui prepare`) — nitro-ui.com/docs/native-modules.
- iOS: generated Swift package `NitroUIApp`; `AppDelegate` calls
  `nitroUIRegisterAppModules()` inside `application(_:didFinishLaunchingWithOptions:)`
  **before** `super.application`. Android: Activity initializers via
  `nitroUI.android.activityInitializer` in the module `package.json`.
- Nitrogen output committed under `nitrogen/generated/`; CLI writes `.nitro/`.

## Q-N3 — Nitro iOS SPM viability

- **BLOCKED (external):** issue #1045 state and the CocoaPods trunk sunset claim could not
  be verified in-sandbox beyond the RFC's own citation. Follow-up: open
  `margelo/nitro` issue #1045 and the official CocoaPods trunk announcement, record in
  `audit/DECISIONS.md` before **[D-5]** in M5.
- **No blocker for M1:** NitroUI itself already ships SwiftPM-based module builds
  (per Q-N2), and Lynx hosts keep the local dev-pod path; both are compatible with a
  later SPM-first decision.

## Q-U1 — NitroUI package surface (verified)

- `nitro-ui-renderer@0.3.0` — React components (`View`, `Text`, …).
- `nitro-ui-cli@0.3.0` — bin `nitro-ui` (`nitro-ui prepare|ios|android|module|bundle|test`).
- Supporting 0.3.0 packages: `nitro-ui-core`, `nitro-ui-layout`,
  `nitro-ui-layout-starlight`, `nitro-ui-layout-yoga` (separate install),
  `nitro-ui-bundler`, `nitro-ui-runtime`, `nitro-ui-harness`, `nitro-ui-navigation`,
  `nitro-hermes`, `nitro-networking`, `nitro-ui-dev`.
- Runtime = **Hermes** with Static Hermes pre-compiled core; **bundler = Rolldown**.
- **CAUTION:** the npm package literally named `nitro-ui` (0.0.1) belongs to a
  **different** repo (`github.com/nitroUI/nitro`) — do not depend on it. Use
  `nitro-ui-renderer` / `nitro-ui-cli`.

## Q-U2 — Native view registration API

- Nitro views = **Hybrid Views** (`HybridView<Props, Methods>`); rendered from JS via
  `getHostComponent<Props, Methods>('Name', () => viewConfig)` and used as `<Camera />`.
  Underlying object via `hybridRef` (nitro.margelo.com/docs/hybrid-views).
- NitroUI's own primitives (`View`, `Text`, `Image`, …) come from `nitro-ui-renderer`.
  Custom native views are Nitro Hybrid Views. Exact NitroUI wrapper for third-party
  Hybrid Views: **partial** — pattern confirmed via Nitro docs + `nitro-ui` component
  pages; implement in M4 by copying `nitro-ui-haptics`-style examples and the
  `View`/`MaskedView` wrappers.

## Q-U3 — Dev server / bundle format / remote bundle

- Bundler = **Rolldown**; plugins listed in `app.json` `bundler.plugins`, default-export a
  `BundlerPluginFactory` returning Rolldown plugins (nitro-ui.com/docs/bundler-plugins).
- Library dual builds select a `"nitro-ui"` export condition **before** `import`/`default`
  in `package.json#exports`. This is our engine-resolution mechanism analog
  (`strata:nitro` condition → use same ordering trick).
- Dev flow `bun run start`, `i`/`a` to build/open; remote/QR bundle loading for a
  prebuilt host: **BLOCKED** — read `nitro-ui-cli` `bundle` command + example host next.

## Q-U4 — Starlight / Yoga alignment with Lynx 4.2.0

- NitroUI default layout engine = **Lynx Starlight**; Yoga optional via
  `nitro-ui-layout-yoga` pinned to the `nitro-ui-renderer` version; switch with
  `app.json { "layoutEngine": "nitro-ui-layout-yoga" }` then `nitro-ui prepare`.
- Version alignment of the bundled Starlight against Lynx engine 4.2.0: **BLOCKED** —
  inspect `nitro-ui-layout-starlight@0.3.0`'s vendored Starlight commit next. Fallback
  R7 (pin Yoga for parity-critical views) stands.

## Q-L2 — Lynx NAPI runtime vs napi-rs

- `@lynx-js/weak-node-api@0.1.0` = "Lynx-friendly weak Node-API headers + scaffolding CLI
  for N-API addons on Android/iOS/Harmony/macOS"; iOS ships `LynxWeakNodeAPI` pod,
  sources live in `lynx-family/primjs` (npm readme).
- `@lynx-js/autolink-codegen@0.6.0` emits N-API addon bindings + `napi_module_register`
  registration for `types/napi-native-module.d.ts` (npm readme) — official NAPI support
  exists.
- PrimJS 4.2.1 is pinned with the `napi` subspec (`Podfile:38`), so the runtime has NAPI.
- **BLOCKED (needs S1):** whether `napi-rs`-emitted symbols (napi4+) resolve against
  `weak-node-api` on iOS+Android at engine 4.2.0. This is the M1 spike. **Fallback F1 is
  already viable** (classic ObjC/Java wrappers calling a Rust C-ABI/JNI), so M1 never stalls.

## Q-L5 — rspeedy plugin surface + conditionNames

- `@lynx-js/rspeedy@0.19.0` exposes `tools.rspack` (Rspack config merged via
  `webpack-merge`) — `node_modules/@lynx-js/rspeedy/dist/index.d.ts` (`tools.rspack`
  documented near lines 2821-2867). Rspack supports `resolve.conditionNames`, so the
  `strata:lynx` condition is settable through `tools.rspack.resolve.conditionNames`.
- A NAPI Rspack plugin (Rust) can be registered via `tools.rspack.plugins`.
- Fallback F5 (alias plugin) remains available and is cheap.

---

## Decisions recorded this milestone

- **[D-0]** npm scope: `@strata/*` and `@stratajs/*` return 404 (no packages published);
  `@getstrata/*` is **taken** (`@getstrata/core@3.8.0`). Decision: **target `@strata`,
  fallback `@stratajs`** (never `@getstrata`). Final publish-time ownership check still
  required before M8.
- **[D-1]** Exit criterion met with one explicit BLOCKED set (Q-L3 engine thread,
  Q-N3 SPM/trunk, Q-U3 remote bundle, Q-U4 Starlight pin, Q-L2 napi-rs) — all have
  pre-committed fallbacks; none blocks M1.
- **[D-2]** deferred to M1 S1 as planned. No repo evidence contradicts the R1/F1 fallback.
