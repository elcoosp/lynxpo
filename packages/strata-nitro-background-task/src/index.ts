import { NitroModules } from 'react-native-nitro-modules';
import type { BackgroundTaskModule } from '../nitro/BackgroundTaskModule.nitro';

export const backgroundTask =
  NitroModules.createHybridObject<BackgroundTaskModule>('BackgroundTaskModule');

export type { BackgroundTaskModule };
