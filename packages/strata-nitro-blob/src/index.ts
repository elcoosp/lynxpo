import { NitroModules } from 'react-native-nitro-modules';
import type { BlobModule } from '../nitro/BlobModule.nitro';

export const blob = NitroModules.createHybridObject<BlobModule>('BlobModule');

export type { BlobModule };
