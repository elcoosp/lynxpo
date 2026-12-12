import { NitroModules } from 'react-native-nitro-modules';
import type { SensorsModule } from '../nitro/SensorsModule.nitro';

export const sensors =
  NitroModules.createHybridObject<SensorsModule>('SensorsModule');

export type { SensorsModule };
