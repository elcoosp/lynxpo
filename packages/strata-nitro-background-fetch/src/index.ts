import { NitroModules } from 'react-native-nitro-modules';
import type { BackgroundFetchModule } from '../nitro/BackgroundFetchModule.nitro';

export const backgroundFetch =
  NitroModules.createHybridObject<BackgroundFetchModule>(
    'BackgroundFetchModule',
  );

export type { BackgroundFetchModule };
