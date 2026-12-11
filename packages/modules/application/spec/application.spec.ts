/**
 * @module application
 * @platforms android,ios
 * @native-package com.lynxpo.application
 * @class B
 *
 * Lifted from legacy types/index.d.ts. Review migration/application/report.json.
 */
export interface ApplicationModuleSpec {
  /** @thread js @sync */
  applicationName(): string;
  /** @thread js @sync */
  applicationId(): string;
  /** @thread js @sync */
  nativeApplicationVersion(): string;
  /** @thread js @sync */
  nativeBuildVersion(): string;
  /** @thread js @sync */
  androidId(): string;
  /** @thread js @sync */
  getInstallationTime(): number;
  /** @thread js @sync */
  getLastUpdateTime(): number;
}
