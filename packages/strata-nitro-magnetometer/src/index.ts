import { NitroModules } from 'react-native-nitro-modules';
import type { MagnetometerModule } from '../nitro/MagnetometerModule.nitro';

export const magnetometer =
  NitroModules.createHybridObject<MagnetometerModule>('MagnetometerModule');

export type { MagnetometerModule };
