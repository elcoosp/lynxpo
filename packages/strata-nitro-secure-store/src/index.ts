import { NitroModules } from 'react-native-nitro-modules';
import type { SecureStoreModule } from '../nitro/SecureStoreModule.nitro';

export const secureStore =
  NitroModules.createHybridObject<SecureStoreModule>('SecureStoreModule');

export type { SecureStoreModule };
