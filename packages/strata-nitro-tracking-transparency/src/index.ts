import { NitroModules } from 'react-native-nitro-modules';
import type { TrackingTransparencyModule } from '../nitro/TrackingTransparencyModule.nitro';

export const trackingTransparency =
  NitroModules.createHybridObject<TrackingTransparencyModule>(
    'TrackingTransparencyModule',
  );

export type { TrackingTransparencyModule };
