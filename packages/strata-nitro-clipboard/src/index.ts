import { NitroModules } from 'react-native-nitro-modules';
import type { ClipboardModule } from '../nitro/ClipboardModule.nitro';

export const clipboard =
  NitroModules.createHybridObject<ClipboardModule>('ClipboardModule');

export type { ClipboardModule };
