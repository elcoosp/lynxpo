import { NitroModules } from 'react-native-nitro-modules';
import type { LocalNotificationsModule } from '../nitro/LocalNotificationsModule.nitro';

export const localNotifications =
  NitroModules.createHybridObject<LocalNotificationsModule>(
    'LocalNotificationsModule',
  );

export type { LocalNotificationsModule };
