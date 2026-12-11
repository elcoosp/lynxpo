/**
 * @module speech
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.speech
 *
 * OS-API shim module (AVSpeechSynthesizer / TextToSpeech). This is a
 * playback-only surface (no recording), so no `@permission` annotation
 * applies. The legacy `any` voices return resolves to a typed record
 * array (the legacy facade already typed it as an array; the codemod's
 * Record fallback is corrected here).
 */
export interface SpeechModuleSpec {
  /** @thread js @sync */
  isSpeaking(): boolean;

  /** @thread js @sync */
  supported(): boolean;

  /** @thread js @sync */
  voices(): Array<Record<string, unknown>>;
}
