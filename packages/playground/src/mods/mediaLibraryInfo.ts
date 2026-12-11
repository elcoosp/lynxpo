import { useCallback, useEffect, useState } from '@lynx-js/react';
import { mediaLibrary } from '@strata/media-library';

export interface ModuleAction {
  label: string;
  onPress: () => void;
}

export interface ModuleInfo {
  rows: { label: string; value: string }[];
  loading: boolean;
  error: Error | null;
  actions: ModuleAction[];
}

/**
 * Fetches media library permission state, album count, and asset total. Also exposes a
 * "Request permission" action so the runtime grant can be verified on-device.
 */
export function useMediaLibraryInfo(): ModuleInfo {
  const [rows, setRows] = useState<{ label: string; value: string }[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<Error | null>(null);

  const refresh = useCallback(async () => {
    try {
      const perms = await mediaLibrary.permissionsAsync();
      const albums = await mediaLibrary.albumsAsync();
      const assets = await mediaLibrary.assetsAsync();

      setRows([
        {
          label: 'Permission',
          value: typeof perms.status === 'string' ? perms.status : '—',
        },
        {
          label: 'Albums',
          value: String(Array.isArray(albums) ? albums.length : 0),
        },
        {
          label: 'Total assets',
          value:
            typeof assets.totalCount === 'number'
              ? String(assets.totalCount)
              : '—',
        },
      ]);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err : new Error(String(err)));
    } finally {
      setLoading(false);
    }
  }, []);

  const requestPermission = useCallback(() => {
    try {
      mediaLibrary.requestPermission();
    } catch (err) {
      setError(err instanceof Error ? err : new Error(String(err)));
    } finally {
      setTimeout(() => void refresh(), 600);
    }
  }, [refresh]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return {
    rows,
    loading,
    error,
    actions: [{ label: 'Request permission', onPress: requestPermission }],
  };
}
