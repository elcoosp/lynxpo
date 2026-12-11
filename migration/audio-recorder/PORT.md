# audio-recorder M8 port brief

## Origin

New M8 module (no legacy twin). Recorder half of Expo SDK's
expo-audio (playback remains `@strata/audio`): availability,
microphone permissions, start/pause/resume/stop with JSON options,
status polling. Native shims (AVAudioRecorder / MediaRecorder) land
at integration time; generated bindings exist now.

## Target

- Spec: `packages/modules/audio-recorder/spec/audio-recorder.spec.ts`
  (`@native-package com.lynxpo.audiorecorder`), Class A, with
  `@permission` RECORD_AUDIO / NSMicrophoneUsageDescription from
  frozen `docs/permissions/` data on the permission + recording
  methods.
- Core: `crates/strata-m-audio-recorder` (serde_json + shared
  contacts snapshot): options validation (extension/sampleRate/
  channels/bitRate ranges), session state machine
  (idle→recording⇄paused→stopped, paused spans excluded from
  elapsed), metering conversions (linear ↔ dBFS, -160 floor).
- Package: `@strata/audio-recorder` dual-engine exports.

## Acceptance

- Rust core tests: options validation matrix, state-machine
  transitions + elapsed accounting incl. pause spans, metering
  conversion anchors.
- Generated dual-engine contract suite (8 methods).
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/
  check:codegen/check:types/check:prebuild/check:routes/check:go/doctor/biome.

## Addendum: authored Swift shim (M8 module, no legacy twin)

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) implementing the generated spec directly:
hardware-availability checks and granted/undetermined permission
snapshots for CoreMotion sensors with listener registration as a
safe no-op until the native event bridge lands; honest
unavailable answers where iOS exposes no API (light sensor, hinge,
age signals). Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android Kotlin twins and host
autolink wiring for the M8 set remain a follow-up (the host build
does not yet register these modules on either platform).

## Addendum: authored Kotlin shim (M8 module, no legacy twin)

Authored Kotlin shim (`android/.../<Module>.kt`,
`@LynxNativeModule` JS name preserved) implementing the generated
spec directly, mirroring the Swift shim: real sensor availability
checks (Android exposes TYPE_LIGHT, unlike iOS), permission
snapshots, MediaRecorder recording, NotificationManager scheduling
with AlarmManager triggers and a dynamically registered receiver,
honest unavailable answers where no Android API is linked.
Verified by the aggregate `pnpm check:native:android` compile.
Host registration (apps/go module wiring + iOS autolink) remains a
follow-up on both platforms.
