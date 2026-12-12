import { NitroModules } from 'react-native-nitro-modules';
import type { SqliteModule } from '../nitro/SqliteModule.nitro';

export const sqlite =
  NitroModules.createHybridObject<SqliteModule>('SqliteModule');

export type { SqliteModule };
