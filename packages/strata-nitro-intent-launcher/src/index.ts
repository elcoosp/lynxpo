import { NitroModules } from 'react-native-nitro-modules';
import type { IntentLauncherModule } from '../nitro/IntentLauncherModule.nitro';

export const intentLauncher =
  NitroModules.createHybridObject<IntentLauncherModule>('IntentLauncherModule');

export type { IntentLauncherModule };
