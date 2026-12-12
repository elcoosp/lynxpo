import { NitroModules } from 'react-native-nitro-modules';
import type { AppIntegrityModule } from '../nitro/AppIntegrityModule.nitro';

export const appIntegrity =
  NitroModules.createHybridObject<AppIntegrityModule>('AppIntegrityModule');

export type { AppIntegrityModule };
