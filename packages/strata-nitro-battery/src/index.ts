import { NitroModules } from 'react-native-nitro-modules';
import type { BatteryModule } from '../nitro/BatteryModule.nitro';

export const battery =
  NitroModules.createHybridObject<BatteryModule>('BatteryModule');

export type { BatteryModule };
