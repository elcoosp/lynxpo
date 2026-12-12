import { NitroModules } from 'react-native-nitro-modules';
import type { NetworkAddonsModule } from '../nitro/NetworkAddonsModule.nitro';

export const networkAddons =
  NitroModules.createHybridObject<NetworkAddonsModule>('NetworkAddonsModule');

export type { NetworkAddonsModule };
