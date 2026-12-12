import { NitroModules } from 'react-native-nitro-modules';
import type { LocationModule } from '../nitro/LocationModule.nitro';

export const location =
  NitroModules.createHybridObject<LocationModule>('LocationModule');

export type { LocationModule };
