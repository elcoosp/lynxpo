/**
 * @module calendar
 * @platforms android,ios
 * @class A
 * @native-package com.lynxpo.calendar
 * @native Calendar
 *
 * Portable calendar core. The Rust core owns calendar/event record
 * parsing, ISO date-range validation and filtering, event-draft
 * validation, and permission snapshots (shared with contacts); native
 * shims only read EventKit / the Android calendar provider. Legacy
 * `any` list returns resolve to typed record arrays (the legacy facade
 * already typed them as arrays; the codemod's Record fallback is
 * corrected here).
 */
export interface CalendarSpec {
  /** @thread js @sync */
  getCalendars(): Array<Record<string, unknown>>;

  /** @thread js @sync */
  getEvents(startDate: string, endDate: string): Array<Record<string, unknown>>;

  /** @thread js @sync */
  requestPermissions(): Record<string, unknown>;

  /** @thread js @sync */
  getPermissions(): Record<string, unknown>;

  /** @thread js @sync */
  createEvent(title: string, startDate: string, endDate: string): string;
}
