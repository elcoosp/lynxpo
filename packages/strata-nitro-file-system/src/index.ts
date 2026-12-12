import { NitroModules } from 'react-native-nitro-modules';
import type { FileSystemModule } from '../nitro/FileSystemModule.nitro';

export const fileSystem =
  NitroModules.createHybridObject<FileSystemModule>('FileSystemModule');

export type { FileSystemModule };
