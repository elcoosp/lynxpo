import { NitroModules } from 'react-native-nitro-modules';
import type { AudioModule } from '../nitro/AudioModule.nitro';

export const audio =
  NitroModules.createHybridObject<AudioModule>('AudioModule');

export type { AudioModule };
