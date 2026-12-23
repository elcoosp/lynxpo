/* eslint-env jest */
/**
 * Jest setup for the Nitro host: native hybrid objects cannot exist in a
 * plain Node test process, so every method resolves to undefined.
 */
jest.mock('react-native-nitro-modules', () => {
  const hybrid = new Proxy({}, { get: () => jest.fn(async () => undefined) });
  return { NitroModules: { createHybridObject: () => hybrid } };
});
