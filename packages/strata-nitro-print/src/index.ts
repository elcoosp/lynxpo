import { NitroModules } from 'react-native-nitro-modules';
import type { PrintModule } from '../nitro/PrintModule.nitro';

export const print =
  NitroModules.createHybridObject<PrintModule>('PrintModule');

export type { PrintModule };
