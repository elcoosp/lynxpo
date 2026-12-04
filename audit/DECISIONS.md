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

## [D-2] Rust binding path (NAPI vs F1) — DEFERRED to M1 (S1)

- **Status:** pending.
- **Pre-committed fallback:** F1 = Rust C-ABI + generated ObjC `@objc` Lynx module /
  Kotlin wrapper. Repo evidence already proves this matches the current transport, so
  M1 can proceed on either branch without stalling.
