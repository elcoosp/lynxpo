/**
 * @module sqlite
 * @platforms android,ios
 * @class A
 * @native-package com.strata.sqlite
 *
 * Portable SQLite core. The Rust core owns database open/exec/query semantics;
 * native shims only resolve the on-device database path.
 */
export interface SqliteModuleSpec {
  /** @thread js @sync */
  openDatabase(name: string): void;

  /** @thread js @sync */
  execSync(query: string): Array<Record<string, unknown>>;

  /** @thread js @sync */
  getAllSync(query: string): Array<Record<string, unknown>>;
}
