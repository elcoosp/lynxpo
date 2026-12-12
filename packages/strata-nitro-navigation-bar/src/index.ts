import { NitroModules } from 'react-native-nitro-modules';
import type { NavigationBarModule } from '../nitro/NavigationBarModule.nitro';

export const navigationBar =
  NitroModules.createHybridObject<NavigationBarModule>('NavigationBarModule');

export type { NavigationBarModule };
