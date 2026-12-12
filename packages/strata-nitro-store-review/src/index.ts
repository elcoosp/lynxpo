import { NitroModules } from 'react-native-nitro-modules';
import type { StoreReviewModule } from '../nitro/StoreReviewModule.nitro';

export const storeReview =
  NitroModules.createHybridObject<StoreReviewModule>('StoreReviewModule');

export type { StoreReviewModule };
