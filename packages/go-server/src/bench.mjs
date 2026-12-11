/**
 * In-process facade bench for the Strata Go dev server (M7).
 *
 * Measures host-process facade dispatch costs with recording mock
 * natives (the same NativeModules proxy pattern as the playground
 * module-facades tests): empty sync call overhead, and a 1 KiB
 * secure-store round-trip through the async facade wrapper.
 * On-device numbers come from `apps/bench` (Rust core + FFI) on CI
 * hardware; this endpoint exists so `pnpm go:dev` can report facade
 * overhead interactively while developing.
 */

const store = new Map();

function installMockNatives() {
  const recorderFor = (moduleName, method) => {
    if (moduleName === 'SecureStoreModule') {
      if (method === 'setItemAsync') {
        return async (key, value) => {
          store.set(key, value);
        };
      }
      if (method === 'getItemAsync') {
        return async (key) => store.get(key) ?? null;
      }
      if (method === 'deleteItemAsync') {
        return async (key) => {
          store.delete(key);
        };
      }
    }
    return () => true;
  };
  const moduleProxy = (moduleName) =>
    new Proxy(
      {},
      {
        get: (_target, method) => recorderFor(moduleName, String(method)),
      },
    );
  globalThis.NativeModules = new Proxy(
    {},
    { get: (_target, moduleName) => moduleProxy(String(moduleName)) },
  );
}

let facadesPromise = null;

function loadFacades() {
  facadesPromise ??= (async () => {
    installMockNatives();
    const device = await import('../../modules/device/facade/lynx.ts');
    const secureStore = await import(
      '../../modules/secure-store/facade/lynx.ts'
    );
    return { device, secureStore };
  })();
  return facadesPromise;
}

async function measureEmptyCall(device) {
  const iterations = 2000;
  for (let i = 0; i < 20; i += 1) device.device.isDevice();
  const start = performance.now();
  for (let i = 0; i < iterations; i += 1) device.device.isDevice();
  return ((performance.now() - start) * 1_000_000) / iterations;
}

async function measureStringRoundTrip(secureStore) {
  const payload = 'x'.repeat(1024);
  const iterations = 200;
  await secureStore.secureStore.setItemAsync('bench-key', payload);
  const start = performance.now();
  for (let i = 0; i < iterations; i += 1) {
    await secureStore.secureStore.setItemAsync('bench-key', payload);
    await secureStore.secureStore.getItemAsync('bench-key');
  }
  return ((performance.now() - start) * 1_000_000) / iterations;
}

/**
 * Run the facade bench suite. Returns host-process mock-native
 * timings (ns/op); the authoritative on-device regression gate is
 * `pnpm bench:check` (Rust core + FFI + static main-hop scan).
 */
export async function runFacadeBench() {
  const { device, secureStore } = await loadFacades();
  const [emptyCall, stringRoundTrip] = await Promise.all([
    measureEmptyCall(device),
    measureStringRoundTrip(secureStore),
  ]);
  return {
    engine: 'host-process-mock-native',
    metrics: {
      facade_empty_call: {
        unit: 'ns/op',
        value: Math.round(emptyCall * 10) / 10,
      },
      facade_string_1kb_roundtrip: {
        unit: 'ns/op',
        value: Math.round(stringRoundTrip * 10) / 10,
      },
    },
    note: 'Facade dispatch overhead measured in the dev-server process with recording mock natives; on-device numbers via apps/bench on CI hardware.',
  };
}
