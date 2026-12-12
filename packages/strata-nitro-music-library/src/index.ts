import { NitroModules } from 'react-native-nitro-modules';
import type { MusicLibraryModule } from '../nitro/MusicLibraryModule.nitro';

export const musicLibrary =
  NitroModules.createHybridObject<MusicLibraryModule>('MusicLibraryModule');

export type { MusicLibraryModule };
