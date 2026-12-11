import { useEffect, useState } from '@lynx-js/react';

/**
 * Loading/error snapshot shared by every Strata React helper. This is
 * the shape the legacy per-module `use*` hooks hand-rolled (value +
 * loading + error); `@strata/react` provides it once so facades stay
 * plain objects and hooks stay one-liners in app code.
 */
export interface ResourceState<T> {
  value: T | undefined;
  loading: boolean;
  error: Error | null;
}

/**
 * Run `load` on mount (and when `deps` change), exposing
 * `{value, loading, error}`. Both synchronous facade methods and
 * Promise-returning async methods fit: sync loaders are wrapped in a
 * resolved Promise, so callers never branch on sync/async.
 *
 * @example
 * const { value: device, loading, error } = useResource(() => deviceFacade.brand());
 * const { value: perms } = useResource(() => camera.cameraPermissionsAsync(), [retry]);
 */
export function useResource<T>(
  load: () => T | Promise<T>,
  deps: readonly unknown[] = [],
): ResourceState<T> {
  const [value, setValue] = useState<T | undefined>(undefined);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<Error | null>(null);

  useEffect(() => {
    let mounted = true;
    setLoading(true);
    setError(null);
    Promise.resolve()
      .then(load)
      .then((next) => {
        if (!mounted) return;
        setValue(next);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (!mounted) return;
        setError(err instanceof Error ? err : new Error(String(err)));
        setLoading(false);
      });
    return () => {
      mounted = false;
    };
    // `load` is intentionally re-created per render by callers; `deps`
    // is the explicit invalidation contract (mirrors useEffect deps).
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);

  return { value, loading, error };
}

/**
 * A Suspense-shaped resource: `read()` returns the value, throws the
 * in-flight Promise while pending (React Suspense contract), and
 * throws the load error once failed. `refresh()` (re)starts the load.
 */
export interface Resource<T> {
  read(): T;
  refresh(): Promise<T>;
  readonly state: ResourceState<T>;
}

/**
 * Create a lazy resource. Loading starts on the first `read()` or
 * `refresh()` call, never eagerly at creation time.
 */
export function createResource<T>(load: () => Promise<T>): Resource<T> {
  let state: ResourceState<T> = {
    value: undefined,
    loading: false,
    error: null,
  };
  let pending: Promise<T> | null = null;

  const start = (): Promise<T> => {
    if (pending) return pending;
    state = { value: state.value, loading: true, error: null };
    pending = load().then(
      (value) => {
        state = { value, loading: false, error: null };
        pending = null;
        return value;
      },
      (err: unknown) => {
        const error = err instanceof Error ? err : new Error(String(err));
        state = { value: undefined, loading: false, error };
        pending = null;
        throw error;
      },
    );
    // Avoid unhandled-rejection noise when nobody awaits the refresh;
    // `read()` still throws the stored error synchronously afterwards.
    pending.catch(() => {});
    return pending;
  };

  return {
    read(): T {
      if (state.error) throw state.error;
      if (state.value !== undefined) return state.value;
      throw start();
    },
    refresh(): Promise<T> {
      pending = null;
      return start();
    },
    get state(): ResourceState<T> {
      return state;
    },
  };
}
