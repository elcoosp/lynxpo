import { NitroModules } from 'react-native-nitro-modules';
import type { ScreenOrientationModule } from '../nitro/ScreenOrientationModule.nitro';

export const screenOrientation =
  NitroModules.createHybridObject<ScreenOrientationModule>(
    'ScreenOrientationModule',
  );

export type { ScreenOrientationModule };
