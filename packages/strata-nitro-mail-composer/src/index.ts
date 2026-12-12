import { NitroModules } from 'react-native-nitro-modules';
import type { MailComposerModule } from '../nitro/MailComposerModule.nitro';

export const mailComposer =
  NitroModules.createHybridObject<MailComposerModule>('MailComposerModule');

export type { MailComposerModule };
