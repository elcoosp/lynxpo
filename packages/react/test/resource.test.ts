import { beforeEach, describe, expect, it, vi } from 'vitest';

const effects: Array<() => unknown> = [];
const setters: Array<ReturnType<typeof vi.fn>> = [];

vi.mock('@lynx-js/react', () => ({
  useState: (initial: unknown) => {
    const set = vi.fn();
    setters.push(set);
    return [initial, set];
  },
  useEffect: (effect: () => unknown) => {
    effects.push(effect);
  },
}));

import { createResource, useResource } from '../src/index.ts';

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

describe('@strata/react useResource', () => {
  beforeEach(() => {
    effects.length = 0;
    setters.length = 0;
  });

  it('resolves sync loaders into value state', async () => {
    const load = vi.fn(() => 'brand-x');
    const state = useResource(load);
    expect(state).toEqual({ value: undefined, loading: true, error: null });
    expect(setters).toHaveLength(3);

    effects[0]?.();
    await tick();

    expect(load).toHaveBeenCalledTimes(1);
    expect(setters[0]).toHaveBeenCalledWith('brand-x');
    expect(setters[1]).toHaveBeenLastCalledWith(false);
  });

  it('resolves async loaders and reports loading transitions', async () => {
    const load = vi.fn(async () => 42);
    useResource(load);
    effects[0]?.();
    // Loading is re-asserted before the loader settles.
    expect(setters[1]).toHaveBeenCalledWith(true);
    await tick();
    expect(setters[0]).toHaveBeenCalledWith(42);
    expect(setters[1]).toHaveBeenLastCalledWith(false);
    expect(setters[2]).not.toHaveBeenCalledWith(expect.any(Error));
  });

  it('captures loader errors as Error instances', async () => {
    useResource(async () => {
      throw new Error('boom');
    });
    effects[0]?.();
    await tick();
    expect(setters[2]).toHaveBeenCalledWith(
      expect.objectContaining({ message: 'boom' }),
    );
    expect(setters[1]).toHaveBeenLastCalledWith(false);
  });

  it('cleanup suppresses late resolutions', async () => {
    let resolveLoad: (value: string) => void = () => {};
    useResource(
      () =>
        new Promise<string>((resolve) => {
          resolveLoad = resolve;
        }),
    );
    const cleanup = effects[0]?.() as () => void;
    cleanup();
    resolveLoad('late');
    await tick();
    expect(setters[0]).not.toHaveBeenCalledWith('late');
  });
});

describe('@strata/react createResource', () => {
  it('read() throws the in-flight promise, then returns the value', async () => {
    let calls = 0;
    const resource = createResource(async () => {
      calls += 1;
      return 'ready';
    });

    let thrown: unknown;
    try {
      resource.read();
    } catch (thrownValue) {
      thrown = thrownValue;
    }
    expect(thrown).toBeInstanceOf(Promise);
    await thrown;
    expect(resource.read()).toBe('ready');
    expect(resource.state).toEqual({
      value: 'ready',
      loading: false,
      error: null,
    });
    expect(calls).toBe(1);
  });

  it('read() throws the load error after failure', async () => {
    const resource = createResource(async () => {
      throw new Error('nope');
    });
    await expect(resource.refresh()).rejects.toThrow('nope');
    expect(() => resource.read()).toThrow('nope');
    expect(resource.state.error).toBeInstanceOf(Error);
    expect(resource.state.loading).toBe(false);
  });

  it('refresh() reloads and replaces the value', async () => {
    let calls = 0;
    const resource = createResource(async () => {
      calls += 1;
      return calls;
    });
    await resource.refresh();
    expect(resource.read()).toBe(1);
    await resource.refresh();
    expect(resource.read()).toBe(2);
    expect(calls).toBe(2);
  });
});
