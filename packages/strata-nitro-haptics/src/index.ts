import { NitroModules } from 'react-native-nitro-modules';
import type { HapticsModule } from '../nitro/HapticsModule.nitro';

export const haptics =
  NitroModules.createHybridObject<HapticsModule>('HapticsModule');

export type { HapticsModule };
