import { NitroModules } from 'react-native-nitro-modules';
import type { AgeRangeModule } from '../nitro/AgeRangeModule.nitro';

export const ageRange =
  NitroModules.createHybridObject<AgeRangeModule>('AgeRangeModule');

export type { AgeRangeModule };
