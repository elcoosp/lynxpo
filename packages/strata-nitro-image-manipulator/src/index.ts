import { NitroModules } from 'react-native-nitro-modules';
import type { ImageManipulatorModule } from '../nitro/ImageManipulatorModule.nitro';

export const imageManipulator =
  NitroModules.createHybridObject<ImageManipulatorModule>(
    'ImageManipulatorModule',
  );

export type { ImageManipulatorModule };
