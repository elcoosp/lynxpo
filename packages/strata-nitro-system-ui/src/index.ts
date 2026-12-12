import { NitroModules } from 'react-native-nitro-modules';
import type { SystemUiModule } from '../nitro/SystemUiModule.nitro';

export const systemUi =
  NitroModules.createHybridObject<SystemUiModule>('SystemUiModule');

export type { SystemUiModule };
