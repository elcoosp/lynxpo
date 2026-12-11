/**
 * @module device
 * @platforms android,ios
 * @native-package com.lynxpo.device
 * @class B
 *
 * Lifted from legacy types/index.d.ts. Review migration/device/report.json.
 */
export interface DeviceModuleSpec {
  /** @thread js @sync */
  isDevice(): boolean;
  /** @thread js @sync */
  brand(): string;
  /** @thread js @sync */
  manufacturer(): string;
  /** @thread js @sync */
  modelName(): string;
  /** @thread js @sync */
  designName(): string;
  /** @thread js @sync */
  productName(): string;
  /** @thread js @sync */
  deviceYearClass(): number;
  /** @thread js @sync */
  totalMemory(): number;
  /** @thread js @sync */
  deviceType(): number;
  /** @thread js @sync */
  osName(): string;
  /** @thread js @sync */
  osVersion(): string;
  /** @thread js @sync */
  osBuildId(): string;
  /** @thread js @sync */
  osInternalBuildId(): string;
  /** @thread js @sync */
  osBuildFingerprint(): string;
  /** @thread js @sync */
  platformApiLevel(): number;
  /** @thread js @sync */
  deviceName(): string;
}
