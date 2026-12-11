/**
 * `@strata/react` — the single generated-helper layer for React
 * ergonomics over Strata facades (RFC §3.3 / M4).
 *
 * Engine choice stays build-time (facades resolve via package
 * `exports` conditions); this layer only adds loading/error state
 * management, so hooks never branch on engine or sync/async shape:
 *
 * ```ts
 * import { useResource, createResource } from '@strata/react';
 * import { device } from '@strata/device';
 *
 * const { value: brand, loading, error } = useResource(() => device.brand());
 * ```
 */

export type { Resource, ResourceState } from './resource.ts';
export { createResource, useResource } from './resource.ts';
