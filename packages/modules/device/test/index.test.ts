import { beforeEach, describe, expect, it, vi } from 'vitest';

const { native } = vi.hoisted(() => {
  const native = {
    isDevice: vi.fn(() => true),
    brand: vi.fn(() => 'Apple'),
    manufacturer: vi.fn(() => 'Apple'),
    modelName: vi.fn(() => 'iPhone'),
    designName: vi.fn(() => 'iPhone'),
    productName: vi.fn(() => 'iPhone'),
    deviceYearClass: vi.fn(() => 2024),
    totalMemory: vi.fn(() => 8192),
    deviceType: vi.fn(() => 1),
    osName: vi.fn(() => 'iOS'),
    osVersion: vi.fn(() => '18.0'),
    osBuildId: vi.fn(() => '22A100'),
    osInternalBuildId: vi.fn(() => 'internal'),
    osBuildFingerprint: vi.fn(() => 'fingerprint'),
    platformApiLevel: vi.fn(() => 34),
    deviceName: vi.fn(() => 'testing'),
  };
  (globalThis as unknown as Record<string, unknown>).NativeModules = {
    DeviceModule: native,
  };
  return { native };
});

import { device } from '../facade/lynx';

describe('@strata/device facade', () => {
  beforeEach(() => {
    for (const fn of Object.values(native)) fn.mockClear();
  });

  it('delegates every getter to the native module', () => {
    expect(device.isDevice()).toBe(true);
    expect(device.brand()).toBe('Apple');
    expect(device.manufacturer()).toBe('Apple');
    expect(device.modelName()).toBe('iPhone');
    expect(device.designName()).toBe('iPhone');
    expect(device.productName()).toBe('iPhone');
    expect(device.deviceYearClass()).toBe(2024);
    expect(device.totalMemory()).toBe(8192);
    expect(device.deviceType()).toBe(1);
    expect(device.osName()).toBe('iOS');
    expect(device.osVersion()).toBe('18.0');
    expect(device.osBuildId()).toBe('22A100');
    expect(device.osInternalBuildId()).toBe('internal');
    expect(device.osBuildFingerprint()).toBe('fingerprint');
    expect(device.platformApiLevel()).toBe(34);
    expect(device.deviceName()).toBe('testing');
    expect(native.brand).toHaveBeenCalledOnce();
  });
});
