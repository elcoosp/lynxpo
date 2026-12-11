import { useCallback, useEffect, useState } from '@lynx-js/react';
import { camera } from '@strata/camera';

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
 * Fetches camera + microphone permission state and the available camera types / video
 * codecs. Also exposes a "Request camera permission" action so the runtime grant can be
 * verified on-device (mirrors the image-picker request flow).
 */
export function useCameraInfo(): ModuleInfo {
  const [rows, setRows] = useState<{ label: string; value: string }[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<Error | null>(null);

  const refresh = useCallback(async () => {
    try {
      const cam = await camera.cameraPermissionsAsync();
      const mic = await camera.microphonePermissionsAsync();
      const types = camera.availableCameraTypes();
      const codecs = camera.availableVideoCodecs();

      setRows([
        {
          label: 'Camera permission',
          value: typeof cam.status === 'string' ? cam.status : '—',
        },
        {
          label: 'Mic permission',
          value: typeof mic.status === 'string' ? mic.status : '—',
        },
        {
          label: 'Camera types',
          value: Array.isArray(types) ? types.join(', ') : '—',
        },
        {
          label: 'Video codecs',
          value: Array.isArray(codecs) ? codecs.join(', ') : '—',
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
      camera.requestCameraPermission();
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
    actions: [
      { label: 'Request camera permission', onPress: requestPermission },
    ],
  };
}
