import { useCallback, useEffect, useState } from '@lynx-js/react';
import { contacts } from '@strata/contacts';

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
 * Fetches contacts permission state, contact count, and container count. Also exposes a
 * "Request permission" action so the runtime grant can be verified on-device.
 */
export function useContactsInfo(): ModuleInfo {
  const [rows, setRows] = useState<{ label: string; value: string }[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<Error | null>(null);

  const refresh = useCallback(async () => {
    try {
      const perms = await contacts.permissionsAsync();
      const contactCount = contacts.contactCount();
      const containerCount = contacts.containerCount();

      setRows([
        {
          label: 'Permission',
          value: typeof perms.status === 'string' ? perms.status : '—',
        },
        {
          label: 'Contacts',
          value: typeof contactCount === 'number' ? String(contactCount) : '—',
        },
        {
          label: 'Containers',
          value:
            typeof containerCount === 'number' ? String(containerCount) : '—',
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
      contacts.requestPermission();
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
