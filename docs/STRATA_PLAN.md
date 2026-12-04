# RFC-STRATA-002 — `elcoosp/lynxpo` → **Strata**: a Rust-cored, dual-engine (LynxJS + Nitro/NitroUI) universal SDK

**Status:** Draft for execution · **Supersedes:** RFC-001 and the two interim roadmaps (both contained unverified claims — corrections are listed in §0.︍3 and are binding)
**Audience:** the milestone coding agent (2-core / 4 GB sandbox,︄ no Xcode/Gradle locally — CI runs native gates,‌ you paste failures back,‭ same workflow as `oxide`)
**Prime directives (from this conversation,⁢ restated as invariants):**

1. **Evolve `elcoosp/lynxpo` in place.** `git mv`,︂ never rewrite. History, Changesets, Biome, Turbo, the 843-test suite and the playground survive.‌
2. **Zero hand-written C++.⁯** All shared logic is Rust.‎ All Swift/Kotlin is either (a) generated glue or (b) thin OS-API shims.⁠ One honest exception is documented in §3.1 (Nitrogen's _generated_ C++ is a compiler artefact,︅ like WASM output — you can't use Nitro without it,‎ and you never read or edit it).⁫
3. **100% DRY:** one spec per capability → both official codegens → four native targets.﻿ Breaking every `@lynxpo/*` API is authorized.︃
4. **Zero accidental UI-thread cost**,︃ measured, not asserted (§8).
5. **Expo-scale coverage**, not just parity with the current 66 (M8).
6. Milestones are **roadmap-scale** with explicit non-goals (the `peregrine` anti-looping rule), delivered via your `ship.toml` / PR-body / zip template.

---

## 0. Research status ledger — what is verified,︍ what is not,︈ and corrections

### 0.‎1 Verified this session (evidence in hand)

I read the live repo surface of `elcoosp/lynxpo` (README, root tree, commit history through **Nov 24,︋ 2026**, `fd03327`) and primary sources for Nitro,​ NitroUI and Lynx autolink.︇ Full fact sheets in §1–2. Mid-session, my deep-file extraction and search tools became unavailable (`web_extractor`/`web_search` → "tool does not exist"), so **file-level contents of individual modules are not yet in evidence**.⁫

That is not a hand-wave: **M0 below converts every unverified item into a numbered question (`Q-*`) with the exact file the agent must open and cite.⁠** The agent works inside the cloned repo,︋ where reading is free.︂ Nothing downstream is permitted to assume an answer;︋ every spike has a decision gate and a pre-committed fallback.︂ This is how the plan stays grounded without me fabricating file contents I have not seen.︂

### 0.︂2 Evidence classes used throughout

| Tag       | Meaning                                                                                       |
| --------- | --------------------------------------------------------------------------------------------- |
| **[V]**   | Verified this session from repo/docs/release notes (cited in §1–2)                            |
| **[Q-n]** | Open question; M0/M1 spike must answer with `file:line` citation before dependent work starts |
| **[D-n]** | Decision gate: recorded outcome + fallback, blocking                                          |

### 0.︎3 Corrections to my earlier drafts (binding — do not build the old versions)

| #   | Earlier claim (wrong/ungrounded)                                   | Corrected position                                                                                                                                                                                                                                                                                             |
| --- | ------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| C1  | "Golden parity = identical bundle hashes for Nitro vs Lynx builds" | Nonsense — different engines emit different bundles. Parity = **byte-idempotent codegen** (your existing `check:codegen` pattern, extended) + **behavioral contract parity** (one test suite, both facades) + on-device smoke parity (§8).                                                                     |
| C2  | Swift `@_silgen_name` to call Rust                                 | Hack, unstable, rejected. Swift imports Rust's **C ABI via a generated header + module map** (standard, supported). Kotlin calls Rust via **generated JNI** (`jni` crate), not `external fun` guesswork.                                                                                                       |
| C3  | "Nitro modules execute synchronously on the UI thread"             | Nitro calls are synchronous **JSI on the JS thread**. _NitroUI's view rendering_ is synchronous on the main thread. OS calls that must be main-thread get a **generated, explicit hop** annotated `@thread main` (§3.5).                                                                                       |
| C4  | "Zero C++" including Nitro's binding layer                         | Nitro _is_ "a statically compiled binding layer to JSI" in C++ **[V]**. Policy: **zero authored C++**; Nitrogen output is generated, committed, idempotency-gated, never edited. If you ever want literally zero C++ artifacts, Nitro support is off the table — that's an engine constraint, stated honestly. |
| C5  | Shared **C++** core for SQLite/crypto                              | Deleted. Shared cores are **Rust crates** (`rusqlite`, RustCrypto, etc.), exposed via NAPI / C-ABI / JNI from generated glue.                                                                                                                                                                                  |
| C6  | Generic "weeks 1–12" phases                                        | Replaced by M0–M8 with tasks, paths, commands, local vs CI gates, non-goals, exit criteria.                                                                                                                                                                                                                    |

---

## 1. Grounded audit of `elcoosp/lynxpo` (all **[V]** unless tagged)

### 1.‍1 Repo facts that constrain the plan

| Fact                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Evidence                             | Consequence for Strata                                                                                                                                                                  |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 66 twin-native modules `@lynxpo/mods-*` + playground; build **67/67**, typecheck **68/68**, tests **843/843**, codegen **66/66**, `native-android: BUILD SUCCESSFUL`                                                                                                                                                                                                                                                                                                                                       | commit `fd03327`, Nov 24 2026        | These five counters are the **migration scoreboard**. Every wave must end with them green at the new counts.                                                                            |
| Module anatomy: `src/index.ts` (facade `getX`/`useX`), `src/generated/*`, `android/` Kotlin twin, `ios/` **Objective-C** twin, `lynx.lib.json`, `types/index.d.ts`                                                                                                                                                                                                                                                                                                                                         | README "How it works"                | SSOT inputs already exist (`types/` + `lynx.lib.json`). Strata's codemod lifts them into one spec; ObjC twins are ported (Swift shims / Rust cores), not carried.                       |
| Codegen: `npx lynx-autolink-codegen` reads `lynx.lib.json` + `types/`; `pnpm check:codegen` gates drift                                                                                                                                                                                                                                                                                                                                                                                                    | README                               | **Keep this tool untouched** as a downstream compiler. Same for Nitrogen later. Our Rust codegen sits _upstream_ of both.                                                               |
| Autolink: hosts scan `node_modules` for `lynx.lib.json`; iOS via `cocoapods-lynx-library` gem, Android via `org.lynxsdk.lynx.library-build` Gradle plugin                                                                                                                                                                                                                                                                                                                                                  | README                               | Lynx distribution channel preserved as-is. Nitro channel added in parallel.                                                                                                             |
| iOS runtime needs `?enable_napi_addon=true`; Android addon default-on; modules surface as `NativeModules.<Mod>` (null-safe accessors from the "ktts" generator)                                                                                                                                                                                                                                                                                                                                            | README + renovate commit Aug 15 2026 | Lynx iOS module transport = **Node-API addon runtime** → Rust `napi-rs` compatibility is the single highest-risk unknown → **S1 spike, M1, with fallback**.                             |
| Engine pinning: Explorer / pods / Maven must share minor **4.2.0**                                                                                                                                                                                                                                                                                                                                                                                                                                         | README                               | Strata inherits a hard **engine-version alignment gate** (G7).                                                                                                                          |
| Toolchain pins: TS **^6.0.3** (TS 7.0.2 removed `ScriptTarget`/`createScanner`, breaks rspeedy **0.19.0**; README quickstart shows 0.18.4 / Rsbuild+Rspack 2.2.9), Biome **2.6.8**, Node ≥20.19 (CI: 24), pnpm **12.16.1**, Java **21**, podspecs iOS **12.0+**, Vitest v8 thresholds **60/60/60/50**                                                                                                                                                                                                      | root tree + deps commit Nov 24 2026  | Keep pins. Our codegen parses TS with **oxc (Rust)** → immune to the TS-compiler-API removal. Do not "upgrade TS to 7" as a side quest (non-goal).                                      |
| Permissions: frozen data in `docs/permissions/`; `packages/playground/perms-doc/perms.json`; an `android-permissions` build plugin detects `NativeModules.NativePermissionsModule.requestPermission("<literal>")` call sites and injects `<uses-permission>`                                                                                                                                                                                                                                               | README                               | Prebuild (M5) consumes this frozen data — **zero hardcoded permission data** invariant already exists here; extend, don't reinvent.                                                     |
| Playground: 6 entries (`main`, `hostshowcase`, `hostdemo`, `hostmin`, `hostsingle`, `hostsync`); `src/mods-registry.ts` + facade tests enforce demo coverage; `LynxpoHost` registers 13 custom views (`<linear-gradient>` CAGradientLayer, `<blur-view>`, `<symbols>`, `<mesh-gradient>` iOS18+, `<glass-effect>` iOS26, `<video>` AVPlayerLayer, `<gl-view>` CAMetalLayer, `<camera-view>` AVCaptureVideoPreviewLayer, `<lynxpo-dom>` WKWebView, `<image>`, `<checkbox>`, `<ui-button>`, `<widget-card>`) | README                               | The registry-enforced conformance pattern is **kept and generalized** into the dual-engine parity harness. `LynxpoHost` evolves into **Strata Go** (M7), not a new app.                 |
| Host/CI commands: `pnpm host:ios`, `pnpm host:bundle:copy`, `pnpm check:native:android`, `pnpm check:native:ios`; `npm pack --dry-run` audit per module; `scripts/` contains a "parallel binding synchronization workflow tool" (Nov 7)                                                                                                                                                                                                                                                                    | README + commits                     | Existing gate names are preserved as aliases; the binding-sync script is a codemod-pipeline precursor to inspect in T0.2.                                                               |
| iOS-only modules exist and "report honestly on Android instead of faking data" (Sign in with Apple, Live Photos — `live-photoInfo.ts` in commit history)                                                                                                                                                                                                                                                                                                                                                   | README + commits                     | **Platform-honesty invariant** carried into the spec schema (`platforms: ['ios']` → generated Android stub returns typed `UnsupportedPlatform`, never fake data).                       |
| Languages: TS 45.4%, **ObjC 19.2%**, **Java 16.2%**, Kotlin 11.2%, C 3%, Ruby 2.5%; commit "Fix **Java** async methods to return Object to match generated specs"                                                                                                                                                                                                                                                                                                                                          | repo stats + commits                 | Android side is **not purely Kotlin** — generated bindings and/or host code include Java. **[Q-3]** locates exactly what is Java vs Kotlin before codemods touch it.                    |
| Status: pre-1.0, all modules `0.1.0`, Changesets publishing wired on `main` push but **nothing published yet**; Apache-2.0; legacy `lynxpo` CLI already removed in favor of official tooling                                                                                                                                                                                                                                                                                                               | README                               | Clean slate for the `@strata/*` namespace **without deprecation shims**. The "official toolchain only" philosophy is preserved: Strata adds an upstream compiler, never forks upstream. |

### 1.︆2 What Strata keeps vs kills

**Keep:** workspace topology, Turbo `dependsOn` build graph, Biome config, Changesets pipeline, Vitest+coverage culture,⁬ `check:codegen` idempotency culture, playground-as-conformance, `docs/permissions/` frozen data, autolink manifests, engine-pinning rule, pack-audit gate, Apache-2.0.
**Kill:** `getX`/`useX` facade pattern; hand-written ObjC twins;︂ hand-written Java/Kotlin binding glue;︋ the `types/` ↔ `lynx.lib.json` ↔ facade triplication (replaced by one spec);⁯ any runtime engine detection in facades.︄

---

## 2. Engine constraint sheets

### 2.︆1 Margelo Nitro (`margelo/nitro`,︃ `react-native-nitro-modules`)

**[V]**

- "Insanely fast native **C++, Swift or Kotlin** modules with a **statically compiled binding layer to JSI**" (repo description). Specs are TS interfaces (`*.nitro.ts`) extending `HybridObject`;⁡ **`nitrogen`** generates the C++ JSI spec + Swift protocol / Kotlin abstract base;⁤ you implement in Swift/Kotlin (or C++ — we won't).
- `nitro.json` config: `cxxNamespace` (relative to `margelo.nitro`),⁯ per-platform namespaces; Kotlin generated code lives under `com.margelo.nitro.core.*`.⁠
- Swift `HybridObject`s dropped `hybridContext`/`memorySize` in v0.19.0 (Dec 2024) — Swift API is still evolving;‍ pin an exact version in M1.‭
- Nitrogen perf work ongoing (94× codegen speedup merged Aug 2025);⁣ `BUILD_LIBRARY_FOR_DISTRIBUTION` / Swift library-evolution issue #696; **iOS SPM support issue #1045 open since Nov 2025**.⁠
- npm `react-native-nitro-modules` actively released (Nov 3, 2026).

**[Q-N1]** Exact current Nitro version + Swift/Kotlin HybridObject lifecycle & threading doc → read `nitro.margelo.com/docs/nitro-modules`,︊ `docs/getting-started/how-to-build-a-nitro-module`,︊ `docs/getting-started/configuration-nitro-json`,︊ and `packages/react-native-nitro-modules` source at the pinned tag.⁠
**[Q-N2]** Autolinking mechanism for a **NitroUI** host (vs classic RN host) → read nitro-ui repo (§2.2) + Nitro autolinking source.⁭
**[Q-N3]** SPM viability today (#1045 state) → drives **[D-5]** (M5): SPM-first host vs local dev-pod.︊ External signal **[V]**: CocoaPods trunk stops accepting **new** podspecs **Dec 2,︄ 2026** (three days ago;︇ verify against official CocoaPods announcement in T0.︉4).︉ Local development pods (the Lynx gem path) are unaffected.

**Hard constraints:** JSI calls are synchronous on the JS thread;︃ main-thread OS work needs explicit dispatch;︃ Nitro's generated C++ is unavoidable (C4).

### 2.⁯2 Margelo NitroUI (`margelo/nitro-ui`)

**[V]**

- Launched ~Nov 2026 (Margelo + Callstack announcement;︆ trending this week).﻿ "Build native iOS and Android apps with React and TypeScript."
- "**Renders real UIKit and Android views, synchronously on the main thread**"; "Calls Swift and Kotlin through **typed bindings that Nitro generates**."
- **Layout engine is pluggable;⁮ default is Lynx's Starlight,︄ Yoga optional** (first-impression write-up, Dec 2026).
- Reference module libs exist: `nitro-ui-share`,⁡ `nitro-ui-haptics`,⁡ `nitro-ui-clipboard` (mrousavy) — these are the **canonical examples to copy patterns from**,‍ and they overlap our pilot set deliberately.︅

**[Q-U1]** Package surface: do `nitro-ui-renderer`,⁯ `nitro-ui-cli` exist under those names?︆ Bundler = Rolldown? Static Hermes runtime?⁤ → read `github.com/margelo/nitro-ui` README + `packages/*/package.json` + example app at a pinned commit.⁫ **Every NitroUI-dependent task in this RFC is gated on Q-U1's answer sheet.︎**
**[Q-U2]** Native view registration API (the equivalent of Lynx's element registration) → read `nitro-ui-haptics`/renderer source + example views.⁭
**[Q-U3]** Dev-server/bundle format + how a prebuilt host loads a remote bundle (our Go-app QR flow) → read CLI + example host.⁤
**[Q-U4]** Starlight version/license alignment with Lynx engine 4.‌2.‌0.‌

**Risk posture:** NitroUI is days old.‪ The module layer therefore targets **Nitro classic (RN new-arch host) as well**, so 66 modules are never blocked by NitroUI churn.⁭ NitroUI-specific surface is confined to `adapters/nitro-ui/` + the Go host.⁣

### 2.3 LynxJS (`lynx-family/lynx`,⁮ `lynx-family/lynx-stack`)

**[V]**

- Autolink: "a Lynx native library is an npm package that ships any combination of **Elements, Native Modules, and Services**"; tooling must match the app's release channel;‍ `create-lynx-library` scaffolds; **`@lynx-js/autolink-codegen` scans declarations annotated `/** @lynxmodule */`**.⁠
- `autolink-codegen@0.3.0`: scaffolding + codegen for **Node-API addon libraries** (#2958). `create-lynx-library@0.5.2`: shared Node-API sources built against **`@lynx-js/weak-node-api`** on every platform (#3403).
- rspeedy: v0.⁬9.⁬0 at Lynx 3.‎2 (May 2025) → **0.18.4/0.⁤19.⁤0** in lynxpo (Nov 2026); TS support **5.︊1.︊6–6.0.x**; Rspack-based (2.⁡2.⁡9 in lynxpo).⁣
- lynxpo runtime facts (§1.1): iOS NAPI addon runtime behind `enable_napi_addon=true`;︈ `NativeModules.<Mod>` JS surface; engine **4.︆2.︆0** alignment.︉

**[Q-L1]** Exact binding transport per platform in lynxpo: read `packages/modules/<simple>/ios/*.{h,m,mm}`,﻿ `android/**/*.{java,kt}`,﻿ `src/generated/*` — is iOS a NAPI addon (C 3%?), ObjC `LynxModule`,‭ or both? Is Android `@LynxMethod` Java/Kotlin, NAPI, or both? **This decides the Rust binding path per platform.⁡**
**[Q-L2]** Does Lynx's NAPI runtime (iOS + Android) support the Node-API version `napi-rs` emits (napi4+),︇ and does `weak-node-api` change symbol resolution?︂ → read `lynx-stack` `weak-node-api` source + lynx engine NAPI host source at 4.︎2.︎0.︎ **Spike S1.**
**[Q-L3]** Which thread do Lynx module methods run on per platform?⁮ → engine module-manager source.‪
**[Q-L4]** Element (custom view) registration API on both platforms → read `LynxpoHost` view registrations (13 existing examples are the ground truth).︉
**[Q-L5]** rspeedy plugin surface for native (Rust/NAPI) Rspack plugins + `resolve.conditionNames` support → rspeedy docs `tools.rspack` / config source.

---

## 3. Target architecture

### 3.︇1 The compile graph (one spec, two official codegens,︂ four targets)

```
                          ┌────────────────────────────────────────────┐
                          │  spec/<module>.spec.ts   (SSOT, per module) │
                          │  restricted TS subset + JSDoc annotations   │
                          │  @platform @thread @core @hot @permission   │
                          └───────────────┬────────────────────────────┘
                                          │ strata-codegen (Rust, oxc_parser)
                 ┌────────────────┬───────┴────────┬───────────────────┐
                 ▼                ▼                ▼                   ▼
        types/index.d.ts   nitro/<M>.nitro.ts   crates/strata-m-<name>/   ios/Sources/*.swift
        lynx.lib.json      nitro.json           ├ core.rs  (HAND-WRITTEN) android/.../*.kt
                 │                │             ├ napi.rs  (generated)    (generated glue +
                 ▼                ▼             ├ cabi.rs  (generated)     thin OS shims)
        @lynx-js/autolink-   nitrogen           └ jni.rs   (generated)
        codegen (UNCHANGED)  (UNCHANGED)                │
                 │                │                     │ cargo build per target
                 ▼                ▼                     ▼
        Lynx bindings      Nitro C++ JSI glue     .node (Lynx NAPI, if S1 passes)
        (src/generated/*)  (GENERATED artifact,   libstrata_m_<name>.a (iOS, C-ABI→Swift)
                            never edited — C4)   libstrata_m_<name>.so (Android, JNI→Kotlin)
                 └────────┬───────┘
                          ▼
                 src/index.ts facade (generated, engine-resolved at BUILD time)
                 + contract tests + playground entry + mods-registry row (generated)
```

**Authoring surface per module = 2 files:** `spec/<module>.spec.ts` + logic (`core.rs` for portable modules,‭ or a thin Swift/Kotlin shim for OS-API modules).︎ Everything else is generated,︅ committed, and idempotency-gated. That is the DRY claim made concrete and falsifiable (gate G4).

**Module classes (decided per module in the spec,︉ migrated in waves §7):**

| Class                 | Logic lives in                                                                                | Examples (confirmed in repo)                                                                                                            | Rust role                                        |
| --------------------- | --------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------ |
| **A — portable core** | `core.rs` (safe Rust)                                                                         | `sqlite` (rusqlite), `secure-store` (crypto in Rust; key custody stays Keychain/Keystore shims), contacts parsing, image/file utilities | full business logic                              |
| **B — OS-API shim**   | thin Swift/Kotlin (`@objc` where Lynx needs it)                                               | haptics, status-bar, device, network, clipboard, Sign-in-with-Apple, Live Photos                                                        | none in runtime; Rust generates all glue + specs |
| **C — native view**   | one `UIView`/`android.view.View` subclass per platform, shared by both engines' registrations | the 13 `LynxpoHost` views                                                                                                               | prop/event schema, state machines, codegen       |

Honesty rule: UIKit/AVFoundation/Keystore cannot be Rust.︎ Class B/C shims are **authored Swift/Kotlin, ≤ ~150 LOC target**,⁯ zero binding code.⁣ "Rust-only" applies to shared logic and tooling,⁤ not to denying the OS SDK.︅

### 3.︅2 SSOT spec (exact shape — this is the contract `strata-codegen` implements)

```ts
// packages/modules/haptics/spec/haptics.spec.ts
/** @module haptics
 *  @platforms ios,android
 *  @class B */
export interface HapticsSpec {
  /** @thread main @sync */
  impact(style: 'light' | 'medium' | 'heavy'): void;
  /** @thread main @sync */
  notification(kind: 'success' | 'warning' | 'error'): void;
  /** @thread js @async */
  supportsHaptics(): Promise<boolean>;
}
```

- Restricted subset = intersection of what `autolink-codegen` and `nitrogen` accept **[Q-L1/Q-N1 verify exact supported type grammars; codegen rejects anything outside with a typed diagnostic]**.⁪
- Annotations map: `@thread main` → generated main-queue hop (Nitro) / Lynx platform-thread dispatch per **[Q-L3]**; `@hot` → no-JSON encoding (§3.5); `@permission android:android.permission.CAMERA ios:NSCameraUsageDescription` → feeds M5 prebuild from `docs/permissions/` frozen data; `@platforms ios` → generated Android `UnsupportedPlatform` result (platform-honesty invariant).
- The spec is validated twice: TS-side **valibot** schema for the manifest/config layer, Rust-side structural validation in `strata-codegen` (zero panics; every rejection is a diagnostic with source span).︆

### 3.︆3 Facade DX (breaks `getX`/`useX` completely)

```ts
import { haptics } from '@strata/haptics';
await haptics.impact('light'); // promises for async, direct returns for sync

import { camera } from '@strata/camera';
const perm = await camera.requestPermissions(); // typed, platform-honest
```

- **Build-time engine resolution,︅ zero runtime branching:** dual builds `dist/lynx/` + `dist/nitro/`,︍ selected via package `exports` conditions (`"strata:lynx"` / `"strata:nitro"`) consumed by rspeedy/Rspack `resolve.conditionNames` and the NitroUI bundler **[Q-L5/Q-U1 verify; fallback F5: a 20-line alias plugin we ship anyway for the router]**.︃ A CI static check (G6) greps generated facades for engine-detection patterns and fails on any hit.‭
- React ergonomics (permissions, async state) live in **one** generated helper layer `@strata/react` (Suspense-friendly resource wrappers),︊ not 66 hand-rolled hooks.︎
- Namespace availability: `@strata` on npm is likely taken → T0.︇6 checks and records fallback (`@stratajs` / `@getstrata`);︇ repo name `elcoosp/strata` via `gh repo rename` (history/stars/issues preserved).

### 3.4 Views (Class C)

One shared platform view (e.g. `StrataGradientView.swift` wrapping `CAGradientLayer` — lifted from the existing ObjC implementation,︃ not rewritten from imagination) + **two generated registrations**: Lynx element (per **[Q-L4]**, patterns copied from `LynxpoHost`) and NitroUI view factory (per **[Q-U2]**, patterns copied from nitro-ui example views).︂ Prop/event schemas, defaults, and prop-diffing logic are generated from the spec into both registrations — the view subclass contains rendering only.⁮

### 3.⁮5 Performance model (measured — budgets in §8)

- Nitro path: JSI static bindings,︋ primitives by value,⁤ strings UTF-8 once,︇ buffers as `ArrayBuffer` **[Q-N1 confirm current ArrayBuffer API]**;‌ records on cold paths may cross as JSON (serde_json), `@hot` methods use generated flat encodings — **no JSON on hot paths,︎ enforced by codegen audit + bench**.‬
- Lynx path: NAPI (S1) or C-ABI shim (F1); same encoding rules.‭
- Threading: `@thread js` methods must perform **zero main-thread hops** (instrumented counter in Go harness asserts 0);﻿ `@thread main` methods generate exactly one hop,︂ with a re-entrancy guard (never `main.sync` from main).
- Budgets are **baseline-relative** (your G11 golden-parity culture): M1 records baselines;⁭ gates fail on >20% regression, not on invented absolute numbers.︉

---

## 4. Monorepo: history-preserving transformation map

| Today (**[V]**)                     | After (M0 `git mv` unless noted)                                                                                                                                                                                                                                            |
| ----------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| repo `elcoosp/lynxpo`               | `elcoosp/strata` (rename, not recreate)                                                                                                                                                                                                                                     |
| `packages/modules/<name>/`          | same path; inside: `spec/` **new**, `types/`+`lynx.lib.json` become **generated**, `src/index.ts` becomes **generated**, `src/generated/` stays (autolink-codegen output), `ios/` ObjC → `ios/Sources/*.swift` (ported in waves), `android/` → Kotlin shims + generated JNI |
| `packages/playground/`              | same path; entries + `mods-registry.ts` become generated-conformance                                                                                                                                                                                                        |
| `LynxpoHost` (in-repo host)         | `apps/go/` (M7, `git mv` + dual-engine evolution)                                                                                                                                                                                                                           |
| `docs/permissions/`                 | unchanged (frozen source of truth)                                                                                                                                                                                                                                          |
| `scripts/` (binding-sync tool etc.) | `scripts/legacy/` after inspection; replaced by `crates/strata-codemod`                                                                                                                                                                                                     |
| —                                   | **new** `Cargo.toml` (workspace), `crates/strata-{codegen,codemod,prebuild,router,cli,ffi}/`, `packages/core/` (schema+react), `AGENTS.md`, `.github/workflows/` extended                                                                                                   |

Target crates (all edition 2024,⁣ MSRV pinned in T0.︄7,︄ `#![deny(clippy::all)]`,︄ zero `.unwrap()` outside tests, `catch_unwind` at every FFI/NAPI boundary):

```
crates/
  strata-codegen/   # oxc_parser; spec → {lynx inputs, nitro specs, rust glue, swift/kt glue, facade, tests, demo}
  strata-codemod/   # oxc; legacy types/+lynx.lib.json+facades → specs; test rewriting; wave runner
  strata-ffi/       # shared C-ABI/JNI/NAPI scaffolding runtime (error mapping, string/buffer conventions)
  strata-m-*/       # per-module Class-A cores (rusqlite, RustCrypto, …)
  strata-prebuild/  # plist, quick-xml, entitlements, SPM Package.swift / Gradle emission (M5)
  strata-router/    # app/ dir → manifest + .d.ts + native bundler plugins (M6)
  strata-cli/       # `strata` binary: generate | migrate | prebuild | doctor | go (napi-rs bindings for JS callers)
```

---

## 5. Milestones M0–M8 (agent-buildable)

> Every milestone ships via your template: branch `m<N>-<slug>`,⁠ zip deliverable, PR body (§10.3), `ship.toml` entry. **Local gates** = runnable in the 2-core/4GB sandbox; **CI gates** = full runners,‪ failures pasted into next prompt.︌ Each milestone lists **Non-goals** to prevent knob-looping.⁮

### M0 — Ground truth, rename, workspace skeleton (no behavior change)

**Objective:** convert every **[Q]** into cited answers;︋ land the Rust workspace + renamed scope with all five existing counters still green.﻿

**Tasks**

- T0.1 `git clone https://github.com/elcoosp/lynxpo.git strata && cd strata && pnpm install && pnpm build && pnpm test` → record counters (expect 67/68/843/66 + native flags per §1.1).
- T0.2 **Write `scripts/audit.ts`** emitting `audit/modules.json`: for each of the 66 modules — name, class guess (A/B/C), platforms, method count, async count, permissions referenced, view tags, LOC per language,‎ Java-vs-Kotlin file list.⁤ Source of the full 66-name list is `packages/modules/*` (do not trust any external list).‪
- T0.‪3 **Answer Q-L1,‪ Q-L3, Q-L4** by reading: one simple module (`clipboard` or `haptics`),‍ one complex (`camera` **and** `sqlite`),⁬ one iOS-only (Sign-in-with-Apple / live-photos), `src/generated/*` of each, `LynxpoHost` registration files, `scripts/` binding-sync tool. Output `audit/ANSWERS.md` with `file:line` citations.
- T0.︊4 **Answer Q-N1.‎.‎N3, Q-U1..U4, Q-L2, Q-L5** from upstream sources at pinned commits/tags (URLs in §2); record Nitro version,︍ nitro-ui package surface,︎ weak-node-api constraints, CocoaPods trunk announcement.⁪ Output: same answers file + `audit/PINS.json`.⁢
- T0.5 Root `Cargo.toml` workspace + `crates/strata-ffi` skeleton + `rust-toolchain.toml`;︊ `rustup target add aarch64-apple-ios aarch64-apple-ios-sim aarch64-linux-android x86_64-linux-android`;︊ `cargo install cargo-ndk` (CI only).
- T0.‭6 Scope check (`npm view @strata` etc.), record decision **[D-0]**; `gh repo rename strata` (user action); `git mv` per §4 **only for paths that don't break counters** (module internals move in waves,⁮ not now).
- T0.7 `AGENTS.md` (§10.1) + `.github/workflows/rust.yml` (G2) + extend existing CI with audit-artifact upload.‌

**Deliverables:** `audit/modules.json`,⁤ `audit/ANSWERS.md`,⁤ `audit/PINS.json`,⁤ workspace skeleton, renamed scope decision.⁮
**Local gates:** G0 (fmt/clippy/build/test/typecheck/check:codegen at old counters),︅ G2-local (`cargo fmt --check && cargo clippy -D warnings && cargo check`).︉
**CI gates:** existing five counters + G2 full (all four mobile targets compile the empty `strata-ffi`).⁣
**Exit criteria / [D-1]:** every Q answered or explicitly BLOCKED-with-escalation.⁡ **If Q-L2 shows napi-rs incompatible → adopt F1 (§9) before M1; the plan does not stall.︃**
**Non-goals:** no module migration,︈ no facade changes,︇ no Nitro code yet,‌ no TS/Biome/rspeedy upgrades.

### M1 — Dual-binding spike: ONE module, ALL four paths,︂ baselines recorded

**Objective:** prove the riskiest plumbing end-to-end with `haptics` (Class B) and a `secure-store` **slice** (Class A: one `setItem/getItem` pair, Rust core + Keychain/Keystore shims), before any mass migration.​

**Tasks**

- T1.︂1 Hand-write the two specs (§3.2 shape, grammar constrained by M0 answers).︇
- T1.2 Minimal `strata-codegen` v0: emit Lynx inputs → run **official autolink-codegen**;︈ emit `*.nitro.ts` + `nitro.json` → run **official nitrogen** at pinned version;‌ emit facade dual-build;︆ emit Swift/Kotlin glue.
- T1.3 Rust: `crates/strata-m-secure-store` (RustCrypto AES-GCM; key custody via shim),︇ `strata-ffi` error/string/buffer conventions, `catch_unwind` boundaries, C-ABI header via `cbindgen` + module map; JNI via `jni` crate.
- T1.4 **S1 (blocking):** napi-rs "hello" addon loads in LynxExplorer iOS (`enable_napi_addon=true`) **and** Android at engine 4.︌2.︌0.︌ Record verdict → **[D-2]**: NAPI path live or F1 (C-ABI + generated `@objc` Swift / Kotlin Lynx wrappers).︎
- T1.‎5 Nitro host smoke: both modules callable from a minimal RN-new-arch test host **and** (if Q-U1 permits) the nitro-ui example app;︈ copy patterns from `nitro-ui-haptics`.‍
- T1.︂6 Go-host seed: wire both modules into existing `LynxpoHost` (iOS + Android) behind the existing `host:*` commands.
- T1.⁮7 **Baseline bench harness** (`apps/bench`): empty-call overhead, string 1KB, buffer 1MB, main-hop counter; run on CI device/simulator; commit `bench/baseline.json` (golden).

**Local gates:** G0, G2-local, G4-local (regen → `git diff --exit-code` for the two modules),︇ contract tests for both modules against engine mocks (both facades).
**CI gates:** G3 (iOS+Android host builds incl.︇ Rust targets), G7 (engine 4.⁢2.⁢0 alignment),︆ S1 verdict artifact,︊ bench baseline artifact.‎
**Exit:** four green paths (Lynx-iOS, Lynx-Android, Nitro-iOS, Nitro-Android) × two modules; **[D-2]** recorded; baselines committed.
**Non-goals:** no router, no prebuild, no other 64 modules,⁬ no perf tuning (only measurement).

### M2 — `strata-codegen` v1: the full compiler + contract-test generator

**Objective:** industrialize M1's hand-rolled pipeline into the complete spec→everything compiler with diagnostics,‍ so waves are mechanical.︃

**Tasks:** full annotation set (`@thread/@hot/@permission/@platforms/@class/@view`);︌ restricted-grammar validator with spanned diagnostics (zero panics); generators for all six outputs (§3.1) incl. **contract tests** (one suite per module,​ run against both engine facades with mocked natives — this replaces the registry↔facade tests' role), playground demo entry + `mods-registry` row; view-spec pipeline (Class C) emitting shared-subclass skeleton + dual registrations; `strata generate --all --check` (idempotency); `strata doctor` (env/pins/version alignment); codegen speed budget (66 modules < 10s on 2 cores — oxc makes this trivial; nitrogen runtime measured and cached by Turbo inputs).
**Local gates:** G0, G2-local, G4 (all generated artifacts byte-idempotent), golden-file tests per generator (`crates/strata-codegen/tests/golden/*` — your rdm-studio G11 pattern).
**CI gates:** same + bench (codegen must not regress runtime baselines).
**Exit:** regenerating M1 modules from specs reproduces M1 outputs byte-for-byte (modulo headers); doctor reports green.
**Non-goals:** no migration of legacy modules yet; no prebuild/router.

### M3 — Mass migration: 64 remaining modules in 4 waves + 843-test adaptation

**Objective:** the entire `@lynxpo/*` surface becomes `@strata/*` via `strata-codemod`, with the scoreboard green at new counts. **This is the milestone the earlier drafts hand-waved; here is the actual pipeline.**

**Codemod pipeline (`crates/strata-codemod`, oxc):**

1. **Lift:** parse legacy `types/index.d.ts` + `lynx.lib.json` + `src/index.ts` → emit `spec/<m>.spec.ts` + `migration/<m>/report.json` (every method mapped; unmappable constructs → typed TODO with span, never silent).
2. **Classify:** from `audit/modules.json` + report → wave assignment; Class-A candidates get a **port brief** (`migration/<m>/PORT.md`: legacy ObjC/Kotlin/Java logic excerpts, API contract, test list, suggested crates) — the structured prompt you feed the agent per module; port acceptance = generated contract suite + legacy behavioral tests green.
3. **Rewrite tests:** the 843 split into (a) facade/registry contract tests → regenerated against new facades, (b) packaging/pack-audit tests → updated expectations for dual `exports`, (c) permission-data tests → unchanged (frozen data), (d) bundle tests → duplicated per engine. Net count must be ≥ 843 with a mapping table `migration/TESTMAP.md` (no test deleted without a row).
4. **Emit + verify:** `strata generate --all` → official codegens → local gates → wave PR.

**Waves (each = one PR, scoreboard green before next):**

| Wave | Scope                                                                                  | Class | Notes                                                                                                                      |
| ---- | -------------------------------------------------------------------------------------- | ----- | -------------------------------------------------------------------------------------------------------------------------- |
| W1   | ~15 simple OS modules (clipboard, device, network, status-bar, …exact list from audit) | B     | pure codemod, no logic porting                                                                                             |
| W2   | ~20 portable-core (sqlite, secure-store full, contacts, file/image utilities…)         | A     | Rust ports via PORT.md briefs; rusqlite/RustCrypto; **SQLite file-format compatibility test vs legacy DB files is a gate** |
| W3   | 13 views + camera + permission-heavy modules                                           | C/B   | shared subclasses lifted from ObjC; dual registration; camera permission flow through `@permission`                        |
| W4   | iOS-only (Sign-in-with-Apple, Live Photos) + remainder                                 | B     | platform-honesty stubs verified by tests                                                                                   |

**Local gates per wave:** G0 (new counters), G2-local, G4, G6 (no runtime engine-branch grep), contract suites both engines.
**CI gates per wave:** G3 both platforms, pack-audit all migrated modules, G7, bench no-regression, W2 extra: golden DB-file parity.
**Exit:** 66/66 migrated; legacy ObjC/Java binding code deleted (shims remain); `TESTMAP.md` complete; Changesets minor-bump train staged (still unpublished).
**Non-goals:** no new capabilities (that's M8), no NitroUI-exclusive features, no facade redesign beyond §3.3.

### M4 — View parity hardening + `@strata/react` + docs site skeleton

**Objective:** all 13 views render identically-behaving on both engines; one React ergonomics layer; per-module docs generated from specs (Expo-style API pages).
**Tasks:** view contract tests (prop→native-state assertions via Go harness screenshots on CI simulators); `@strata/react` generated helpers; `strata docs` emits API reference from specs + `docs/permissions` into `apps/docs` (static site); playground dual-engine entries (each of the 6 entries builds for both engines).
**Gates:** G0/G3/G4 + screenshot-diff gate (baseline-relative, per-view tolerance recorded) + playground dual-build gate.
**Non-goals:** no new views; no design system.

### M5 — `strata-prebuild` (CNG) + SPM-first iOS distribution

**Objective:** declarative native project generation from specs — the Expo config-plugin equivalent, in Rust, consuming the frozen permission data.

**Tasks**

- T5.1 `strata.config.ts` (valibot-validated) → JSON → `strata-prebuild`: `Info.plist` (plist crate), entitlements, `AndroidManifest.xml` (quick-xml, **idempotent merge**, never the read-and-truncate-same-file bug from my earlier draft), permission strings sourced **only** from `docs/permissions/` + `@permission` annotations; replaces the call-site-scraping `android-permissions` plugin with manifest-driven injection (scraping kept as a verification cross-check gate).
- T5.2 **[D-5]** iOS host integration: SPM-first `Package.swift` generation wrapping Rust `.a` xcframeworks + nitrogen output, per Q-N3/#1045 reality; fallback: local dev-pods (Lynx gem path stays for Lynx hosts regardless). CocoaPods-trunk sunset (Dec 2 2026) makes trunk publishing a **non-goal** everywhere.
- T5.3 Android: Gradle settings/library modules emission; `cargo-ndk` orchestration in CI; `.so` size budgets recorded.
- T5.4 `strata prebuild --check` gate: regenerate into temp dir, diff against committed native projects → zero drift.
- T5.5 `strata go init` regenerates the Go app's native project from the module set (dogfood).

**Gates:** G0, G5 (prebuild idempotency + permission-data cross-check), G3 (hosts build from generated projects only), G2 full.
**Non-goals:** no router (M6); no arbitrary user config plugins yet (post-1.0).

### M6 — `strata-router` + CLI DX polish

**Objective:** statically compiled file-based routing for both engines; one CLI (`strata`) as the front door.

**Tasks:** `app/` parser → `routes.manifest.json` + strict `.d.ts` (typed `navigate('/user/[id]', { id })`); virtual module `strata:routes` injected by a **NAPI Rspack plugin** (rspeedy, per Q-L5) and a **native Rolldown plugin** (NitroUI bundler, per Q-U1 — if the bundler differs, the plugin targets whatever Q-U1 found; the manifest/typing layer is bundler-agnostic by design); zero runtime URL parsing (route table + param encoders generated at call sites); `strata dev` orchestrates both dev servers; `strata doctor` extended (pins, targets, engine alignment).
**Gates:** G0, G4 (router codegen idempotent), G6 (static-route check: no runtime resolver in emitted bundles), dual-engine navigation smoke in Go app (CI).
**Non-goals:** no dynamic/remote routes, no deep-link OS integration beyond manifest emission (post-1.0 candidates).

### M7 — Strata Go (dual-engine sandbox) + full CI matrix

**Objective:** the `LynxpoHost` evolution: one prebuilt app per platform embedding **all 66 modules on both engines**, QR-loadable bundles, published as release artifacts — the Expo-Go DX.

**Tasks:** `apps/go` dual-engine shell (engine switcher; Lynx bundle URL flow preserves `?fullscreen=true&enable_napi_addon=true` semantics; NitroUI flow per Q-U3); CI builds prebuilt iOS-sim `.app` + Android `.apk` per pinned engine set (G7), attached to GitHub Releases via `ship.toml` artifacts; dev-server QR for both engines; bench harness runs inside Go on CI devices (perf gate goes live); crash/panic-at-FFI telemetry surfaced in-app (dogfooding the zero-panic invariant).
**Gates:** G3 (Go builds), G7, G8 (device smoke: every module's contract smoke on both engines — the mods-registry pattern scaled), G9 (perf: no >20% regression vs `bench/baseline.json`; main-hop counter = 0 for `@thread js`), release-artifact gate.
**Non-goals:** no app-store distribution of Go; no HarmonyOS (upstream Explorer exists **[V]**, but out of scope until post-1.0).

### M8 — Expo-coverage expansion + 1.0 launch

**Objective:** prove the SSOT payoff on **new** capability and close the Expo gap; publish.

**Tasks:** T8.1 diff `audit/modules.json` against the current Expo SDK module list (agent fetches docs.expo.dev at execution time — do not hardcode a stale list); rank gaps by demand; pick top ~15–20 (candidates to verify: notifications, location, sensors, local-authentication, sharing, store-review, tracking-transparency, screen-capture, speech, calendar, reminders…). T8.2 each new module = spec + logic only; **authoring-cost gate: ≤ 2 authored files, everything else generated** — this is the measurable DRY claim. T8.3 raise Vitest thresholds 60→80; docs site complete; Changesets publish train (`@strata/*` 0.1.0 → npm, first publish in repo history **[V]**); launch per your `oss-virality-strategist` workflow: `ship.toml` virality block, PR-body narrative ("one spec → Lynx + Nitro; zero hand-written C++; Rust cores; measured zero UI-thread cost"), side-by-side demo zip (same TS source, both engines, Go QR).
**Gates:** all G0–G9 + authoring-cost gate + publish dry-run (`npm pack --dry-run` across all packages, already a repo tradition).
**Non-goals:** no web target; no RN-classic-bridge support.

---

## 6. Gate catalog (single source for CI wiring)

| Gate | Command (exact)                                                                                                                                                          | Runner                   | From        |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------ | ----------- |
| G0   | `pnpm build && pnpm typecheck && pnpm test && pnpm check:codegen` (order matters: build before typecheck **[V]**)                                                        | ubuntu/node24            | M0 (exists) |
| G1   | `pnpm biome ci .` (2.6.8 schema)                                                                                                                                         | ubuntu                   | M0 (exists) |
| G2   | `cargo fmt --check && cargo clippy --workspace -D warnings && cargo check --workspace --target {aarch64-apple-ios-sim, aarch64-linux-android, x86_64-unknown-linux-gnu}` | ubuntu + cargo-ndk       | M0          |
| G3   | `pnpm check:native:ios && pnpm check:native:android` (existing) extended to link Rust artifacts + nitrogen output                                                        | macos / ubuntu-java21    | M1          |
| G4   | `strata generate --all && git diff --exit-code` (extends existing 66/66 codegen check to Nitro specs, glue, facades, tests, demos)                                       | ubuntu                   | M2          |
| G5   | `strata prebuild --check` + permission cross-check vs legacy scraper                                                                                                     | ubuntu                   | M5          |
| G6   | static: no engine-branching in facades; no runtime route resolver; no JSON on `@hot` paths (codegen audit)                                                               | ubuntu                   | M3          |
| G7   | engine-pin check: Explorer/pods/Maven minor == `audit/PINS.json` (4.2.0 rule **[V]**)                                                                                    | ubuntu                   | M1          |
| G8   | device/sim smoke: full mods-registry contract run, both engines, in Go                                                                                                   | macos + android emulator | M7          |
| G9   | bench vs `bench/baseline.json`: ≤20% regression; `@thread js` main-hops == 0                                                                                             | CI device                | M7          |
| GP   | contract parity: same suite, both facades, byte-identical _results_ (not bundles — C1)                                                                                   | ubuntu                   | M2          |

Local (sandbox) subset per milestone is listed inline; everything Xcode/Gradle/device is CI-only, failures pasted back — your `oxide` loop.

---

## 7. Risk register (pre-committed fallbacks — no milestone may stall)

| ID  | Risk                                                                 | Gate                                    | Fallback                                                                                                                      |
| --- | -------------------------------------------------------------------- | --------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| R1  | napi-rs incompatible with Lynx weak-node-api/NAPI runtime **[Q-L2]** | S1/[D-2]                                | **F1:** Rust C-ABI + generated `@objc` Swift Lynx module / Kotlin wrapper (same path as Nitro). Zero authored C++ either way. |
| R2  | NitroUI surface churn (days-old framework)                           | Q-U1                                    | Module layer also targets Nitro-classic RN host; NitroUI confined to adapter + Go shell.                                      |
| R3  | Nitro SPM incomplete (#1045)                                         | [D-5]                                   | Local dev-pod wrapper around xcframework; Lynx gem path untouched.                                                            |
| R4  | TS 6.0.x pin vs upstream drift                                       | G0                                      | Codegen is oxc-based (immune); pin held; upgrade is a separate post-1.0 milestone.                                            |
| R5  | ObjC→Swift port behavioral drift (19.2% ObjC **[V]**)                | W3/W4 contract suites + screenshot gate | Keep legacy impl behind a build flag for one wave; delete only after parity green.                                            |
| R6  | SQLite/crypto port data-compat                                       | W2 golden DB-file gate                  | rusqlite version pinned to match legacy SQLite page format; migration test fixtures from legacy DBs.                          |
| R7  | Starlight/Yoga layout divergence in NitroUI                          | Q-U4                                    | Pin Yoga for parity-critical views until Starlight alignment verified.                                                        |
| R8  | Agent sandbox OOM on full workspace                                  | —                                       | Wave-scoped builds (`turbo --filter`), cargo incremental off in CI only; never require local native builds.                   |

---

## 8. Perf & parity harness (replaces C1 garbage)

- **Baseline-relative goldens** (your G11 culture): M1 commits `bench/baseline.json` (empty-call µs, 1KB string, 1MB buffer, hops). G9 fails on >20% regression; improvements re-baseline via explicit PR.
- **Parity = three layers:** (1) byte-idempotent generation (G4), (2) GP behavioral contract suite across both facades with engine mocks (deterministic, CI-cheap), (3) G8 on-device smoke across the full registry. Cross-engine _bundle_ hashes are explicitly **not** a thing.
- **Zero-UI-cost proof:** hop counters compiled into generated glue (debug builds), asserted 0 for `@thread js` in G8/G9 runs.

---

## 9. `AGENTS.md` (drop-in for the repo) + delivery template

### 9.1 Invariants (binding for every milestone prompt)

1. Zero hand-written C++/ObjC. Nitrogen/autolink outputs are generated artifacts: committed, `@generated`-headered, idempotency-gated, never edited.
2. Zero panics across FFI/NAPI/WASM: `catch_unwind` at every boundary; typed error mapping; no `.unwrap()` outside `#[cfg(test)]`.
3. Strict SI units in all Rust cores; durations in `std::time::Duration`, never bare floats.
4. Valibot validation at every TS config boundary; spanned Rust diagnostics in codegen.
5. Zero hardcoded permission data: `docs/permissions/` + `@permission` annotations only.
6. No runtime engine branching in facades; no runtime route resolution.
7. Platform honesty: iOS-only capabilities return typed `UnsupportedPlatform` on Android.
8. Engine minor-alignment (4.2.0 rule) and TS ^6.0.3 pin; changes require a decision record.
9. Scoreboard never red on `main`: build/typecheck/tests/codegen/native counters monotonically maintained through waves; no test deleted without a `TESTMAP.md` row.
10. Milestone scope discipline: touch only listed paths; Non-goals are enforceable review criteria.

### 9.2 Agent prompt skeleton (per milestone — your established loop)

```
MILESTONE: M<N> — <title>
READ FIRST: RFC-STRATA-002 §5.M<N>, audit/ANSWERS.md, audit/PINS.json, AGENTS.md
SCOPE (allowed paths): <explicit list>
NON-GOALS: <from milestone>
TASKS: T<N>.1..k (verbatim from RFC)
LOCAL GATES (must pass before zip): <commands>
CI GATES (will run on PR): <gate IDs>
DELIVER: zip {changed files, migration reports, gate logs}; PR body per §9.3; ship.toml entry
CI FAILURES FROM LAST RUN: <paste block — empty on first run>
DECISIONS DUE: [D-x] — record outcome + evidence in audit/DECISIONS.md
```

### 9.3 PR body template

`Summary` (milestone objective) · `Scoreboard` (five counters before/after) · `Gates` (local ✅ / CI pending IDs) · `Decisions` ([D-x] outcomes + citations) · `Risk deltas` · `Non-goals honored` (checklist) · `Next milestone unblocked: yes/no`.

---

## 10. Immediate execution order

1. **You:** rename repo (`gh repo rename strata`), confirm npm scope fallback preference, paste this RFC as `rfcs/RFC-STRATA-002.md` on a branch.
2. **Agent, first prompt:** M0 exactly as scoped above — its first deliverable is the cited `audit/ANSWERS.md`, which closes every remaining **[Q]** with repo evidence and locks **[D-1]/[D-2]** inputs.
3. M1 spike verdicts arrive with baseline numbers; from M2 onward the waves are mechanical, gated, and paste-back-friendly.

This plan starts from the repo that exists (67/68/843/66 scoreboard, ObjC/Java reality, NAPI-addon iOS transport, frozen permission data, LynxpoHost's 13 views, engine 4.2.0 pin), keeps both official codegens as unmodified downstream compilers, puts every line of shared logic in Rust, and makes each ambitious claim (DRY, zero-UI-cost, Expo coverage) a **measured gate** instead of a slogan.
