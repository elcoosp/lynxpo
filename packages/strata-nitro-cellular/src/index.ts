import { NitroModules } from 'react-native-nitro-modules';
import type { CellularModule } from '../nitro/CellularModule.nitro';

export const cellular =
  NitroModules.createHybridObject<CellularModule>('CellularModule');

export type { CellularModule };
