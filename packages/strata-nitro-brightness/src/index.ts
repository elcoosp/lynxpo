import { NitroModules } from 'react-native-nitro-modules';
import type { BrightnessModule } from '../nitro/BrightnessModule.nitro';

export const brightness =
  NitroModules.createHybridObject<BrightnessModule>('BrightnessModule');

export type { BrightnessModule };
