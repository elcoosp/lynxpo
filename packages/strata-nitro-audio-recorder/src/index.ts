import { NitroModules } from 'react-native-nitro-modules';
import type { AudioRecorderModule } from '../nitro/AudioRecorderModule.nitro';

export const audioRecorder =
  NitroModules.createHybridObject<AudioRecorderModule>('AudioRecorderModule');

export type { AudioRecorderModule };
