import { NitroModules } from 'react-native-nitro-modules';
import type { SpeechModule } from '../nitro/SpeechModule.nitro';

export const speech =
  NitroModules.createHybridObject<SpeechModule>('SpeechModule');

export type { SpeechModule };
