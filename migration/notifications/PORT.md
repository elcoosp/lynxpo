# notifications W3 port brief

## Legacy surface

- `packages/modules/notifications/types/index.d.ts`: `permissionsAsync(): any`,
  `requestPermission(): void`, `isDeviceRegisteredForRemoteMessages(): boolean`,
  `badgeCountAsync(): number`, `devicePushTokenAsync(): any`.
- iOS (`NotificationsModule.m`): `UNUserNotificationCenter` settings →
  `{status, granted, canAskAgain}`; registered-for-remote-messages `YES`;
  badge from `applicationIconBadgeNumber`; APNs token map `{data}` (`""`
  until registration completes).
- Android (`NotificationsModule.java`): `POST_NOTIFICATIONS` (API 33+)
  self-permission → `{status, granted, canAskAgain}`; not registered
  (`false`); badge `0`; token map `{data: ""}`.
- The legacy facade types permissions/token as (Promise of) records and
  badge as a plain number.

## Target

- Spec: `packages/modules/notifications/spec/notifications.spec.ts` with
  `@native-package com.lynxpo.notifications`; `@permission` annotations
  from frozen `docs/permissions/` data — Android-only, because iOS has
  no Info.plist usage key for notifications (documented in the frozen
  id-map; no target invented). No Rust core (Class B).
- Package: `@strata/notifications` dual-engine exports;
  `src/generated/` kept for `check-codegen`; native integration and
  `com.strata.*` namespace cutover deferred.

## Acceptance

- Generated dual-engine contract suite.
- Playground `notificationsInfo` consumes the facade.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/biome.

## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy behavior 1:1; legacy `.h/.m`
deleted. Verified with `swiftc -typecheck` against a protocol
mirror of the generated header. Android twins already matched the
generated specs and were unchanged.
