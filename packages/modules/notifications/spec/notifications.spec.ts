/**
 * @module notifications
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.notifications
 *
 * OS-API shim module (UNUserNotifications / NotificationManager).
 * Permission requirements are declared via `@permission` from the
 * frozen `docs/permissions/` data: Android `POST_NOTIFICATIONS`
 * (API 33+); iOS has no Info.plist key (the system prompts
 * automatically), so no `ios:` target is invented. Legacy `any`
 * returns resolve to records per the legacy facade's typings.
 */
export interface NotificationsModuleSpec {
  /** @thread js @async @permission android:android.permission.POST_NOTIFICATIONS */
  permissionsAsync(): Promise<Record<string, unknown>>;

  /** @thread js @sync @permission android:android.permission.POST_NOTIFICATIONS */
  requestPermission(): void;

  /** @thread js @sync */
  isDeviceRegisteredForRemoteMessages(): boolean;

  /** @thread js @async */
  badgeCountAsync(): Promise<number>;

  /** @thread js @async */
  devicePushTokenAsync(): Promise<Record<string, unknown>>;
}
