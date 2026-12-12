import { NitroModules } from 'react-native-nitro-modules';
import type { LivePhotoModule } from '../nitro/LivePhotoModule.nitro';

export const livePhoto =
  NitroModules.createHybridObject<LivePhotoModule>('LivePhotoModule');

export type { LivePhotoModule };
