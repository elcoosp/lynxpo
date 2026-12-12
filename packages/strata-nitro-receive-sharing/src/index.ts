import { NitroModules } from 'react-native-nitro-modules';
import type { ReceiveSharingModule } from '../nitro/ReceiveSharingModule.nitro';

export const receiveSharing =
  NitroModules.createHybridObject<ReceiveSharingModule>('ReceiveSharingModule');

export type { ReceiveSharingModule };
