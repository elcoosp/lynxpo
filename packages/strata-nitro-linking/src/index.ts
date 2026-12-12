import { NitroModules } from 'react-native-nitro-modules';
import type { LinkingModule } from '../nitro/LinkingModule.nitro';

export const linking =
  NitroModules.createHybridObject<LinkingModule>('LinkingModule');

export type { LinkingModule };
