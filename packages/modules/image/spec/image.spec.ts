/**
 * @module image
 * @platforms android,ios
 * @class A
 * @native-package com.strata.image
 * @native Image
 *
 * Portable image-prefetch core. The Rust core owns prefetch/cache state
 * (in-flight URIs, cached byte sizes); native shims only perform the
 * actual image loads and report completion. The legacy twins are stubs
 * (all no-ops returning `0`/`false`); the core implements the intended
 * Expo surface semantics behind the same method names.
 */
export interface ImageSpec {
  /** @thread js @sync */
  getCacheSize(): number;

  /** @thread js @sync */
  clearCache(): void;

  /** @thread js @sync */
  prefetch(url: string): boolean;

  /** @thread js @sync */
  isImageLoading(uri: string): boolean;

  /** @thread js @sync */
  cancelLoading(uri: string): void;
}
