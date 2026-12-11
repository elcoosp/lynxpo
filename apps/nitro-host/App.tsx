import { haptics } from '@lynxpo/strata-nitro-haptics';
import { secureStore } from '@lynxpo/strata-nitro-secure-store';
import { useEffect, useState } from 'react';
import { Button, StyleSheet, Text, View } from 'react-native';

export default function App() {
  const [status, setStatus] = useState('idle');

  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const supported = await haptics.supportsHaptics();
        haptics.impact('medium');
        haptics.notification('success');
        haptics.selection();
        await secureStore.setItem('spike', 'ok');
        const value = await secureStore.getItem('spike');
        await secureStore.deleteItem('spike');
        if (!cancelled) setStatus(`boot: ${supported && value === 'ok'}`);
      } catch (error) {
        if (!cancelled) setStatus(`boot error: ${String(error)}`);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  const run = async () => {
    try {
      haptics.impact('medium');
      haptics.notification('success');
      haptics.selection();
      const supported = await haptics.supportsHaptics();
      await secureStore.setItem('spike', 'ok');
      const value = await secureStore.getItem('spike');
      await secureStore.deleteItem('spike');
      setStatus(`ok: haptics=${supported} value=${value}`);
    } catch (error) {
      setStatus(`error: ${String(error)}`);
    }
  };

  return (
    <View style={styles.container}>
      <Text style={styles.title}>Strata Nitro host</Text>
      <Button title="Fire haptics" onPress={run} />
      <Text style={styles.status}>{status}</Text>
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    gap: 16,
  },
  title: { fontSize: 20, fontWeight: '600' },
  status: { fontFamily: 'Menlo', fontSize: 12 },
});
