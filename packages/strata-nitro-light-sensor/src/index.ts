import { NitroModules } from 'react-native-nitro-modules';
import type { LightSensorModule } from '../nitro/LightSensorModule.nitro';

export const lightSensor =
  NitroModules.createHybridObject<LightSensorModule>('LightSensorModule');

export type { LightSensorModule };
