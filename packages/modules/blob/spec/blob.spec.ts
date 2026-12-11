/**
 * @module blob
 * @platforms android,ios
 * @class A
 * @native-package com.strata.blob
 *
 * Portable in-memory blob store. The Rust core owns the process-scoped
 * blobId → (bytes, type) registry; payloads cross the bridge base64-
 * encoded, exactly like the legacy twins. The hand-written JS `Blob`
 * class from the legacy facade is replaced by the generated instance.
 */
export interface BlobModuleSpec {
  /** @thread js @sync */
  create(payload: string, type: string): string | null;

  /** @thread js @sync */
  size(blobId: string): number;

  /** @thread js @sync */
  type(blobId: string): string;

  /** @thread js @sync */
  slice(
    blobId: string,
    start: number,
    end: number,
    contentType: string,
  ): string | null;

  /** @thread js @sync */
  bytes(blobId: string): string | null;

  /** @thread js @sync */
  text(blobId: string): string | null;

  /** @thread js @sync */
  arrayBuffer(blobId: string): string | null;
}
