/**
 * @module link-preview
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.linkpreview
 *
 * OS-API shim module (link-metadata fetch). The single async method
 * resolves to a metadata record. No playground showcase hook exists
 * for this module.
 */
export interface LinkPreviewModuleSpec {
  /** @thread js @async */
  generateLinkPreviewAsync(url: string): Promise<Record<string, unknown>>;
}
