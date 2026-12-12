import { NitroModules } from 'react-native-nitro-modules';
import type { DeviceModule } from '../nitro/DeviceModule.nitro';

export const device =
  NitroModules.createHybridObject<DeviceModule>('DeviceModule');

export type { DeviceModule };
