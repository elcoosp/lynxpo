/**
 * @module mail-composer
 * @platforms android,ios
 * @class B
 * @native-package com.lynxpo.mailcomposer
 *
 * OS-API shim module (MFMailComposeViewController / ACTION_SENDTO).
 * Client lists resolve to `string[]` per the legacy facade (codemod
 * Record fallbacks corrected here). `composeAsync` is part of the
 * intended surface (both native twins + legacy facade + playground)
 * even though legacy `types/` omitted it — same drift correction as
 * image-manipulator's `manipulateAsync`.
 */
export interface MailComposerModuleSpec {
  /** @thread js @sync */
  isAvailable(): boolean;

  /** @thread js @sync */
  getClients(): string[];

  /** @thread js @async */
  isAvailableAsync(): Promise<boolean>;

  /** @thread js @async */
  getClientsAsync(): Promise<string[]>;

  /** @thread main @async */
  composeAsync(
    subject: string,
    body: string,
    recipients: string,
  ): Promise<void>;
}
