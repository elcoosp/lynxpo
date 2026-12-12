import { NitroModules } from 'react-native-nitro-modules';
import type { NotificationsModule } from '../nitro/NotificationsModule.nitro';

export const notifications =
  NitroModules.createHybridObject<NotificationsModule>('NotificationsModule');

export type { NotificationsModule };
