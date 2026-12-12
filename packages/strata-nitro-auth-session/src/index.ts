import { NitroModules } from 'react-native-nitro-modules';
import type { AuthSessionModule } from '../nitro/AuthSessionModule.nitro';

export const authSession =
  NitroModules.createHybridObject<AuthSessionModule>('AuthSessionModule');

export type { AuthSessionModule };
