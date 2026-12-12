import { NitroModules } from 'react-native-nitro-modules';
import type { ScreenCaptureModule } from '../nitro/ScreenCaptureModule.nitro';

export const screenCapture =
  NitroModules.createHybridObject<ScreenCaptureModule>('ScreenCaptureModule');

export type { ScreenCaptureModule };
