import { NitroModules } from 'react-native-nitro-modules';
import type { AppearanceModule } from '../nitro/AppearanceModule.nitro';

export const appearance =
  NitroModules.createHybridObject<AppearanceModule>('AppearanceModule');

export type { AppearanceModule };
