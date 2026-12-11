# Strata Nitro host

Minimal React Native 0.88.1 new-architecture host for the M1 spike. It links
both Nitro modules from this workspace:

- `@lynxpo/strata-nitro-haptics`
- `@lynxpo/strata-nitro-secure-store` (Rust C-ABI core)

The boot probe in `App.tsx` calls `supportsHaptics`, impacts, notifications,
selection, and a secure-store `setItem`/`getItem`/`deleteItem` round trip. The
screen shows `boot: true` when both modules succeed.

## Run

From the repository root:

```sh
pnpm host:nitro:ios
pnpm host:nitro:android
```

Each command rebuilds the Rust secure-store library, builds a **Release** app
with the JS bundle embedded (no Metro needed), installs it, and launches it.

Build without launching:

```sh
node scripts/host-nitro.mjs --ios --build-only
node scripts/host-nitro.mjs --android --build-only
```

Selection overrides:

- `STRATA_IOS_SIMULATOR` — simulator name or UDID.
- `STRATA_AVD` — Android AVD name when no device is connected.
- `STRATA_ANDROID_ABI` — build-only ABI, default `arm64-v8a,x86_64`.

## Requirements

- Xcode with an iOS simulator runtime; normal ad-hoc signing (`Sign to Run
  Locally`) is required for Keychain writes to work.
- `ANDROID_HOME` / `ANDROID_SDK_ROOT`, NDK `27.1.12297006`, and a connected
  `arm64-v8a` (or `x86_64`) device or AVD.
- If `ios/.xcode.env.local` exists and points at a removed Node install, update
  it to `export NODE_BINARY=$(command -v node)` or delete it.
