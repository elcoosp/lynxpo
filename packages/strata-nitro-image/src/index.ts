import { NitroModules } from 'react-native-nitro-modules';
import type { ImageModule } from '../nitro/ImageModule.nitro';

export const image =
  NitroModules.createHybridObject<ImageModule>('ImageModule');

export type { ImageModule };
