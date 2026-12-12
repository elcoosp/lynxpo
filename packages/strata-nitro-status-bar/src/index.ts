import { NitroModules } from 'react-native-nitro-modules';
import type { StatusBarModule } from '../nitro/StatusBarModule.nitro';

export const statusBar =
  NitroModules.createHybridObject<StatusBarModule>('StatusBarModule');

export type { StatusBarModule };
