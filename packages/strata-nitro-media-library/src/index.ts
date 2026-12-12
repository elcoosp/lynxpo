import { NitroModules } from 'react-native-nitro-modules';
import type { MediaLibraryModule } from '../nitro/MediaLibraryModule.nitro';

export const mediaLibrary =
  NitroModules.createHybridObject<MediaLibraryModule>('MediaLibraryModule');

export type { MediaLibraryModule };
