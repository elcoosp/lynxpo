import { NitroModules } from 'react-native-nitro-modules';
import type { CryptoModule } from '../nitro/CryptoModule.nitro';

export const crypto =
  NitroModules.createHybridObject<CryptoModule>('CryptoModule');

export type { CryptoModule };
