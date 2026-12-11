/**
 * @module file-system
 * @platforms android,ios
 * @class A
 * @native-package com.strata.filesystem
 *
 * Portable file-system core. The Rust core owns sandbox path resolution
 * (one leading `/` stripped, any `..` rejected) and UTF-8 file IO under a
 * shim-supplied root directory (iOS Documents, Android files dir).
 */
export interface FileSystemModuleSpec {
  /** @thread js @async */
  writeAsStringAsync(path: string, contents: string): Promise<void>;

  /** @thread js @async */
  readAsStringAsync(path: string): Promise<string>;

  /** @thread js @async */
  getInfoAsync(path: string): Promise<Record<string, unknown>>;

  /** @thread js @async */
  makeDirectoryAsync(path: string): Promise<boolean>;

  /** @thread js @async */
  deleteAsync(path: string): Promise<boolean | null>;
}
