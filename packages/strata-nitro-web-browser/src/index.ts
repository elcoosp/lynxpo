import { NitroModules } from 'react-native-nitro-modules';
import type { WebBrowserModule } from '../nitro/WebBrowserModule.nitro';

export const webBrowser =
  NitroModules.createHybridObject<WebBrowserModule>('WebBrowserModule');

export type { WebBrowserModule };
