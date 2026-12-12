import { NitroModules } from 'react-native-nitro-modules';
import type { LocalizationModule } from '../nitro/LocalizationModule.nitro';

export const localization =
  NitroModules.createHybridObject<LocalizationModule>('LocalizationModule');

export type { LocalizationModule };
