import { NitroModules } from 'react-native-nitro-modules';
import type { VideoModule } from '../nitro/VideoModule.nitro';

export const video =
  NitroModules.createHybridObject<VideoModule>('VideoModule');

export type { VideoModule };
