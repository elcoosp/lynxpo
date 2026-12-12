import { NitroModules } from 'react-native-nitro-modules';
import type { LocalAuthenticationModule } from '../nitro/LocalAuthenticationModule.nitro';

export const localAuthentication =
  NitroModules.createHybridObject<LocalAuthenticationModule>(
    'LocalAuthenticationModule',
  );

export type { LocalAuthenticationModule };
