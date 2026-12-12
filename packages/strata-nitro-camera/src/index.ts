import { NitroModules } from 'react-native-nitro-modules';
import type { CameraModule } from '../nitro/CameraModule.nitro';

export const camera =
  NitroModules.createHybridObject<CameraModule>('CameraModule');

export type { CameraModule };
