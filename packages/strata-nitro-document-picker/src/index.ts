import { NitroModules } from 'react-native-nitro-modules';
import type { DocumentPickerModule } from '../nitro/DocumentPickerModule.nitro';

export const documentPicker =
  NitroModules.createHybridObject<DocumentPickerModule>('DocumentPickerModule');

export type { DocumentPickerModule };
