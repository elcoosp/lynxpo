/**
 * @module document-picker
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.documentpicker
 * @native DocumentPicker
 *
 * OS-API shim module (UIDocumentPickerViewController / ACTION_OPEN_DOCUMENT).
 * Despite its `Async` name, `documentAsync` is synchronous in the
 * legacy facade and both twins (presentation on the main thread), so
 * it stays `@sync` (codemod Promise lift corrected). System pickers
 * need no runtime permission on either platform, so no `@permission`
 * annotation applies.
 */
export interface DocumentPickerSpec {
  /** @thread main @sync */
  documentAsync(options: string): Record<string, unknown>;

  /** @thread js @sync */
  isAvailableAsync(): boolean;
}
