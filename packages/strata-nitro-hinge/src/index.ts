import { NitroModules } from 'react-native-nitro-modules';
import type { HingeModule } from '../nitro/HingeModule.nitro';

export const hinge =
  NitroModules.createHybridObject<HingeModule>('HingeModule');

export type { HingeModule };
