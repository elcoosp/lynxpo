import { useEffect, useState } from '@lynx-js/react';
import { cellular } from '@strata/cellular';

export interface ModuleInfo {
  rows: { label: string; value: string }[];
  loading: boolean;
  error: Error | null;
}

/**
 * Fetches native fields in a single synchronous pass over the bridge, returning
 * typed showcase rows. Faithful port of Expo's native module surface.
 */
export function useCellularInfo(): ModuleInfo {
  const [rows, setRows] = useState<{ label: string; value: string }[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<Error | null>(null);

  useEffect(() => {
    try {
      const v0 = cellular.getCellularGeneration();
      const v1 = cellular.getCarrierName();
      const v2 = cellular.getIsoCountryCode();
      const v3 = cellular.getMobileCountryCode();
      const v4 = cellular.getMobileNetworkCode();
      setRows([
        {
          label: 'Generation',
          value: ['Unknown', '2G', '3G', '4G', '5G'][v0] ?? '—',
        },
        { label: 'Carrier', value: v1 ?? '—' },
        { label: 'Country', value: v2 ?? '—' },
        { label: 'MCC', value: v3 ?? '—' },
        { label: 'MNC', value: v4 ?? '—' },
      ]);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err : new Error(String(err)));
    } finally {
      setLoading(false);
    }
  }, []);

  return { rows, loading, error };
}
