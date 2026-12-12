import { NitroModules } from 'react-native-nitro-modules';
import type { QuickActionsModule } from '../nitro/QuickActionsModule.nitro';

export const quickActions =
  NitroModules.createHybridObject<QuickActionsModule>('QuickActionsModule');

export type { QuickActionsModule };
