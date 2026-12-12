import { NitroModules } from 'react-native-nitro-modules';
import type { HealthModule } from '../nitro/HealthModule.nitro';

export const health =
  NitroModules.createHybridObject<HealthModule>('HealthModule');

export type { HealthModule };
