import { NitroModules } from 'react-native-nitro-modules';
import type { KeepAwakeModule } from '../nitro/KeepAwakeModule.nitro';

export const keepAwake =
  NitroModules.createHybridObject<KeepAwakeModule>('KeepAwakeModule');

export type { KeepAwakeModule };
