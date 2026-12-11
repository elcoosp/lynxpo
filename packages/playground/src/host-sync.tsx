import { root } from '@lynx-js/react';
import { device } from '@strata/device';

const s = (v: unknown): string =>
  v === null || v === undefined ? '—' : String(v);

export function HostSync() {
  // Synchronous native getters in the initial render — no re-render, so the
  // engine never re-applies struct props (frame/bounds) via the NSInvocation bridge.
  const txt =
    'LynxPo host renders. ' +
    'Device: ' +
    s(device.brand()) +
    ' ' +
    s(device.modelName()) +
    ' ' +
    s(device.deviceType()) +
    ' ' +
    s(device.osName()) +
    ' ' +
    s(device.osVersion());
  return (
    <view>
      <text>{txt}</text>
    </view>
  );
}

root.render(<HostSync />);
