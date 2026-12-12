import { NitroModules } from 'react-native-nitro-modules';
import type { SplashScreenModule } from '../nitro/SplashScreenModule.nitro';

export const splashScreen =
  NitroModules.createHybridObject<SplashScreenModule>('SplashScreenModule');

export type { SplashScreenModule };
