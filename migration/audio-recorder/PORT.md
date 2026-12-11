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
