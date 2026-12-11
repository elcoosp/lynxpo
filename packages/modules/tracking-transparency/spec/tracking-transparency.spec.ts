/**
 * @module tracking-transparency
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.trackingtransparency
 * @native TrackingTransparency
 *
 * OS-API shim module (App Tracking Transparency). Both methods are
 * synchronous string reads in the legacy facade; `requestAuthorization`
 * presents the ATT prompt and carries the frozen-data-backed
 * `@permission ios:NSUserTrackingUsageDescription` annotation (the
 * raw iOS permissions doc lists the key; Android has no ATT prompt).
 */
export interface TrackingTransparencySpec {
  /** @thread js @sync */
  getAuthorizationStatus(): string;

  /** @thread js @sync @permission ios:NSUserTrackingUsageDescription */
  requestAuthorization(): string;
}
