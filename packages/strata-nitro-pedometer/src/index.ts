import { NitroModules } from 'react-native-nitro-modules';
import type { PedometerModule } from '../nitro/PedometerModule.nitro';

export const pedometer =
  NitroModules.createHybridObject<PedometerModule>('PedometerModule');

export type { PedometerModule };
