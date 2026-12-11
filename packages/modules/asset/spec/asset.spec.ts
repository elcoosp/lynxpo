/**
 * @module asset
 * @platforms android,ios
 * @class B
 * @native-package com.strata.asset
 * @native Asset
 *
 * OS-API shim module (Expo Asset-style uri resolution). Despite their
 * `Async` names, all three methods are synchronous in the legacy
 * facade and both native twins (boolean / record / string returns),
 * so the spec keeps them `@sync` — the codemod's name-based Promise
 * lift is corrected here from facade evidence.
 */
export interface AssetSpec {
  /** @thread js @sync */
  isAvailableAsync(): boolean;

  /** @thread js @sync */
  assetInfoAsync(uri: string): Record<string, unknown>;

  /** @thread js @sync */
  localUriAsync(uri: string): string;
}
