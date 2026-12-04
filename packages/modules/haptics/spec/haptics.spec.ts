/**
 * @module haptics
 * @platforms ios,android
 * @class B
 *
 * Thin OS-API shim. The generated bindings call platform haptic APIs; all
 * binding code and thread hops are generated from the annotations below.
 */
export interface HapticsSpec {
  /** @thread main @sync */
  impact(style: 'light' | 'medium' | 'heavy' | 'rigid' | 'soft'): void;

  /** @thread main @sync */
  notification(kind: 'success' | 'warning' | 'error'): void;

  /** @thread main @sync */
  selection(): void;

  /** @thread js @async */
  supportsHaptics(): Promise<boolean>;
}
