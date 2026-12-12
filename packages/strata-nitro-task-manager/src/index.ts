import { NitroModules } from 'react-native-nitro-modules';
import type { TaskManagerModule } from '../nitro/TaskManagerModule.nitro';

export const taskManager =
  NitroModules.createHybridObject<TaskManagerModule>('TaskManagerModule');

export type { TaskManagerModule };
