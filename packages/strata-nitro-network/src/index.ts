import { NitroModules } from 'react-native-nitro-modules';
import type { NetworkModule } from '../nitro/NetworkModule.nitro';

export const network =
  NitroModules.createHybridObject<NetworkModule>('NetworkModule');

export type { NetworkModule };
