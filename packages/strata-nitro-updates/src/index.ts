import { NitroModules } from 'react-native-nitro-modules';
import type { UpdatesModule } from '../nitro/UpdatesModule.nitro';

export const updates =
  NitroModules.createHybridObject<UpdatesModule>('UpdatesModule');

export type { UpdatesModule };
