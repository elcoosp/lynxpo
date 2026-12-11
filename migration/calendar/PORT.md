# calendar W2 port brief

## Legacy surface

- `packages/modules/calendar/types/index.d.ts`: `getCalendars(): any`,
  `getEvents(startDate, endDate): any`, `requestPermissions(): any`,
  `getPermissions(): any`, `createEvent(title, startDate, endDate): string`.
- iOS (`calendar.m`): real `EKCalendar` list mapping to
  `{id, title, allowsModifications}` with `""` defaults; `getEvents`
  ignores dates and returns `[]`; permissions are a hardcoded
  `{undetermined, false}` stub; `createEvent` returns `""`.
- Android (`Calendar.java`): `getCalendars`/`getEvents` return empty
  arrays (stubs); permissions use an internal granted flag;
  `createEvent` returns `"event-<millis>"`.
- The legacy facade (`src/index.ts`) already types the list methods as
  record arrays and permission methods as records.

## Target

- Spec: `packages/modules/calendar/spec/calendar.spec.ts` with
  `@native-package com.lynxpo.calendar` and `@native Calendar`; list
  returns resolve to `Array<Record<string, unknown>>` (codemod Record
  fallback corrected), permissions to `Record<string, unknown>`.
- Core: `crates/strata-m-calendar` (std + shared `strata-m-contacts`
  permission snapshot). It owns calendar-record parsing (missing
  id/title → `""`), event records with ISO range validation/filtering
  (lexicographic overlap on ISO-8601 strings), event-draft validation
  (non-empty title, end after start), and `event-<millis>` id shaping.
  Typed `Error`, no panics.
- Package: `@strata/calendar` dual-engine exports; `src/generated/`
  kept for `check-codegen`; native integration and `com.strata.*`
  namespace cutover deferred.

## Acceptance

- Rust core tests: calendar parsing defaults, range validation
  (empty/reversed), overlap filtering incl. boundaries, draft
  validation, event-id shape, permission snapshot reuse.
- Generated dual-engine contract suite.
- Playground `calendarInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
