import { NitroModules } from 'react-native-nitro-modules';
import type { BarometerModule } from '../nitro/BarometerModule.nitro';

export const barometer =
  NitroModules.createHybridObject<BarometerModule>('BarometerModule');

export type { BarometerModule };
