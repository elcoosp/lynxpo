import { NitroModules } from 'react-native-nitro-modules';
import type { ContactsModule } from '../nitro/ContactsModule.nitro';

export const contacts =
  NitroModules.createHybridObject<ContactsModule>('ContactsModule');

export type { ContactsModule };
