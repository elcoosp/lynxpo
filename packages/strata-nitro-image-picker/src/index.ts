import { NitroModules } from 'react-native-nitro-modules';
import type { ImagePickerModule } from '../nitro/ImagePickerModule.nitro';

export const imagePicker =
  NitroModules.createHybridObject<ImagePickerModule>('ImagePickerModule');

export type { ImagePickerModule };
