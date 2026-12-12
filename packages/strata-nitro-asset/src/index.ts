import { NitroModules } from 'react-native-nitro-modules';
import type { AssetModule } from '../nitro/AssetModule.nitro';

export const asset =
  NitroModules.createHybridObject<AssetModule>('AssetModule');

export type { AssetModule };
