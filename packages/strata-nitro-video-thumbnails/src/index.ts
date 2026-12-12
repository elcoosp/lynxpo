import { NitroModules } from 'react-native-nitro-modules';
import type { VideoThumbnailsModule } from '../nitro/VideoThumbnailsModule.nitro';

export const videoThumbnails =
  NitroModules.createHybridObject<VideoThumbnailsModule>(
    'VideoThumbnailsModule',
  );

export type { VideoThumbnailsModule };
