/**
 * @module audio-recorder
 * @platforms android,ios
 * @class A
 * @native-package com.strata.audiorecorder
 *
 * Portable audio-recorder core (new in M8; the recorder half of Expo
 * SDK's expo-audio — playback stays with `@strata/audio`). The Rust
 * core owns recording-options validation, the
 * idle/recording/paused/stopped session state machine (paused spans
 * excluded from elapsed time), and metering conversions; native
 * shims drive AVAudioRecorder / MediaRecorder. Recording requires
 * the microphone permission (frozen `docs/permissions/` data).
 */
export interface AudioRecorderSpec {
  /** @thread js @async @permission android:android.permission.RECORD_AUDIO ios:NSMicrophoneUsageDescription */
  isAvailableAsync(): Promise<boolean>;

  /** @thread js @async @permission android:android.permission.RECORD_AUDIO ios:NSMicrophoneUsageDescription */
  getPermissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @async @permission android:android.permission.RECORD_AUDIO ios:NSMicrophoneUsageDescription */
  requestPermissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @async @permission android:android.permission.RECORD_AUDIO ios:NSMicrophoneUsageDescription */
  startRecordingAsync(options: string): Promise<void>;

  /** @thread js @async */
  pauseRecordingAsync(): Promise<void>;

  /** @thread js @async */
  resumeRecordingAsync(): Promise<void>;

  /** @thread js @async */
  stopRecordingAsync(): Promise<string>;

  /** @thread js @async */
  getStatusAsync(): Promise<Record<string, unknown>>;
}
