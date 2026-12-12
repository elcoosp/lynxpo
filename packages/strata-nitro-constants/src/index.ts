import { NitroModules } from 'react-native-nitro-modules';
import type { ConstantsModule } from '../nitro/ConstantsModule.nitro';

export const constants =
  NitroModules.createHybridObject<ConstantsModule>('ConstantsModule');

export type { ConstantsModule };
