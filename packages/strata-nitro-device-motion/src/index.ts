import { NitroModules } from 'react-native-nitro-modules';
import type { DeviceMotionModule } from '../nitro/DeviceMotionModule.nitro';

export const deviceMotion =
  NitroModules.createHybridObject<DeviceMotionModule>('DeviceMotionModule');

export type { DeviceMotionModule };
