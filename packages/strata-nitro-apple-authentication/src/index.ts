import { NitroModules } from 'react-native-nitro-modules';
import type { AppleAuthenticationModule } from '../nitro/AppleAuthenticationModule.nitro';

export const appleAuthentication =
  NitroModules.createHybridObject<AppleAuthenticationModule>(
    'AppleAuthenticationModule',
  );

export type { AppleAuthenticationModule };
