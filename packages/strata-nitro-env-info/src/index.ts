import { NitroModules } from 'react-native-nitro-modules';
import type { EnvInfoModule } from '../nitro/EnvInfoModule.nitro';

export const envInfo =
  NitroModules.createHybridObject<EnvInfoModule>('EnvInfoModule');

export type { EnvInfoModule };
