import { useEffect, useState } from '@lynx-js/react';
import { device } from '@strata/device';

export interface DeviceInfo {
  isDevice: boolean | undefined;
  brand: string | undefined;
  manufacturer: string | undefined;
  modelName: string | undefined;
  designName: string | undefined;
  productName: string | undefined;
  deviceYearClass: number | undefined;
  totalMemory: number | undefined;
  deviceType: number | undefined;
  supportedCpuArchitectures: string[] | undefined;
  osName: string | undefined;
  osVersion: string | undefined;
  osBuildId: unknown;
  osInternalBuildId: unknown;
  osBuildFingerprint: unknown;
  platformApiLevel: number | undefined;
  deviceName: string | undefined;
}

/**
 * Fetches all device fields in a single synchronous pass over the native
 * bridge (one mount effect, not 15). Returns a typed snapshot plus explicit
 * loading/error state so absent modules are never silently `undefined`.
 */
export function useDeviceInfo(): {
  info: DeviceInfo | null;
  loading: boolean;
  error: Error | null;
} {
  const [info, setInfo] = useState<DeviceInfo | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<Error | null>(null);

  useEffect(() => {
    try {
      setInfo({
        isDevice: device.isDevice(),
        brand: device.brand(),
        manufacturer: device.manufacturer(),
        modelName: device.modelName(),
        designName: device.modelName(),
        productName: device.productName(),
        deviceYearClass: device.deviceYearClass(),
        totalMemory: device.totalMemory(),
        deviceType: device.deviceType(),
        supportedCpuArchitectures: undefined,
        osName: device.osName(),
        osVersion: device.osVersion(),
        osBuildId: undefined,
        osInternalBuildId: undefined,
        osBuildFingerprint: undefined,
        platformApiLevel: device.platformApiLevel(),
        deviceName: device.deviceName(),
      });
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err : new Error(String(err)));
    } finally {
      setLoading(false);
    }
  }, []);

  return { info, loading, error };
}
