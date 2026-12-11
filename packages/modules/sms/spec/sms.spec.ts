/**
 * @module sms
 * @platforms android,ios
 * @class B
 * @native-package com.strata.sms
 * @native Sms
 *
 * OS-API shim module (MFMessageComposeViewController / ACTION_SENDTO).
 * `sendSMS` carries the Android-only `@permission
 * android:android.permission.SEND_SMS` annotation from the frozen
 * `docs/permissions/` data (iOS cannot send programmatically without
 * user interaction and has no such permission key).
 */
export interface SmsSpec {
  /** @thread js @sync */
  isAvailable(): boolean;

  /** @thread main @sync @permission android:android.permission.SEND_SMS */
  sendSMS(addresses: string[], message: string): void;
}
