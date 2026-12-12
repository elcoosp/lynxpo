import { NitroModules } from 'react-native-nitro-modules';
import type { CalendarModule } from '../nitro/CalendarModule.nitro';

export const calendar =
  NitroModules.createHybridObject<CalendarModule>('CalendarModule');

export type { CalendarModule };
