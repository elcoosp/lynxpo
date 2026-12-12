import { NitroModules } from 'react-native-nitro-modules';
import type { SharingModule } from '../nitro/SharingModule.nitro';

export const sharing =
  NitroModules.createHybridObject<SharingModule>('SharingModule');

export type { SharingModule };
