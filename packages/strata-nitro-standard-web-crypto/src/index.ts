import { NitroModules } from 'react-native-nitro-modules';
import type { StandardWebCryptoModule } from '../nitro/StandardWebCryptoModule.nitro';

export const standardWebCrypto =
  NitroModules.createHybridObject<StandardWebCryptoModule>(
    'StandardWebCryptoModule',
  );

export type { StandardWebCryptoModule };
