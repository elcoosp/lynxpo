import { NitroModules } from 'react-native-nitro-modules';
import type { FontModule } from '../nitro/FontModule.nitro';

export const font = NitroModules.createHybridObject<FontModule>('FontModule');

export type { FontModule };
