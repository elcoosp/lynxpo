import { NitroModules } from 'react-native-nitro-modules';
import type { ApplicationModule } from '../nitro/ApplicationModule.nitro';

export const application =
  NitroModules.createHybridObject<ApplicationModule>('ApplicationModule');

export type { ApplicationModule };
