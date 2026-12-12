import { NitroModules } from 'react-native-nitro-modules';
import type { SmsModule } from '../nitro/SmsModule.nitro';

export const sms = NitroModules.createHybridObject<SmsModule>('SmsModule');

export type { SmsModule };
