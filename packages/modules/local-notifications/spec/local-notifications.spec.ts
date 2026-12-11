/**
 * @module local-notifications
 * @platforms android,ios
 * @class A
 * @native-package com.strata.localnotifications
 *
 * Portable local-notifications core (new in M8; the scheduling half
 * of Expo SDK's expo-notifications — push tokens/channels/permissions
 * stay with `@strata/notifications` and native integration). The Rust
 * core owns trigger parsing, next-fire computation (time-interval,
 * date, daily/weekly/monthly/yearly in UTC), the scheduling registry,
 * and badge state; native shims register the computed fire dates
 * with UNUserNotificationCenter / NotificationManager alarms.
 * Requests cross the bridge as JSON strings (house convention).
 */
export interface LocalNotificationsSpec {
  /** @thread js @async @permission android:android.permission.POST_NOTIFICATIONS */
  scheduleNotificationAsync(request: string): Promise<string>;

  /** @thread js @async */
  cancelScheduledNotificationAsync(identifier: string): Promise<void>;

  /** @thread js @async */
  cancelAllScheduledNotificationsAsync(): Promise<void>;

  /** @thread js @async */
  getAllScheduledNotificationsAsync(): Promise<Array<Record<string, unknown>>>;

  /** @thread js @async */
  getNextTriggerDateAsync(trigger: string): Promise<string | null>;

  /** @thread js @async */
  getBadgeCountAsync(): Promise<number>;

  /** @thread js @async */
  setBadgeCountAsync(count: number): Promise<boolean>;
}
