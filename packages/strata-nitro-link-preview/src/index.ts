import { NitroModules } from 'react-native-nitro-modules';
import type { LinkPreviewModule } from '../nitro/LinkPreviewModule.nitro';

export const linkPreview =
  NitroModules.createHybridObject<LinkPreviewModule>('LinkPreviewModule');

export type { LinkPreviewModule };
