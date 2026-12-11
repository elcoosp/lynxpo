#!/usr/bin/env node
/**
 * Screenshot parity gate (M4): builds the LynxpoHost iOS app, boots a
 * simulator, launches it, captures the screen, and pixel-diffs
 * against committed goldens in `apps/go/screenshots/`.
 *
 * Usage:
 *   node scripts/screenshot-check.mjs           # compare vs goldens
 *   node scripts/screenshot-check.mjs --update  # (re)capture goldens
 *
 * Requires: Xcode with an iOS simulator runtime installed
 * (`xcodebuild -downloadPlatform iOS`), and the host workspace under
 * `packages/playground/src/host`. In environments without a runtime
 * this script fails fast with guidance instead of producing false
 * results — CI owns the green run.
 */
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import process from 'node:process';
import zlib from 'node:zlib';

const root = path.resolve(import.meta.dirname, '..');
const update = process.argv.includes('--update');
const goldenDir = path.join(root, 'apps/go/screenshots');
const workDir = path.join(root, 'packages/playground/src/host');
const shotName = 'host-launch.png';

function run(command, args, options = {}) {
  console.log(`$ ${command} ${args.join(' ')}`);
  return execFileSync(command, args, {
    cwd: root,
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
    ...options,
  });
}

function requireRuntime() {
  const runtimes = run('xcrun', ['simctl', 'list', 'runtimes']);
  if (!/iOS/.test(runtimes)) {
    console.error(
      'screenshot-check: no iOS simulator runtime installed. ' +
        'Run `xcodebuild -downloadPlatform iOS` (or install via Xcode > Settings > Components), then re-run.',
    );
    process.exit(2);
  }
}

function firstAvailableDevice() {
  const out = run('xcrun', ['simctl', 'list', 'devices', 'available', '-j']);
  const parsed = JSON.parse(out);
  for (const devices of Object.values(parsed.devices ?? {})) {
    const phone = devices.find((d) => d.name.startsWith('iPhone'));
    if (phone) return phone.udid;
  }
  throw new Error('no available iPhone simulator device');
}

/** Minimal PNG decoder (8-bit RGB/RGBA, non-interlaced) for diffing. */
function decodePng(buffer) {
  if (buffer.subarray(0, 8).toString('hex') !== '89504e470d0a1a0a') {
    throw new Error('not a PNG');
  }
  let offset = 8;
  let width = 0;
  let height = 0;
  let bitDepth = 8;
  let colorType = 6;
  const idat = [];
  while (offset < buffer.length) {
    const length = buffer.readUInt32BE(offset);
    const type = buffer.toString('ascii', offset + 4, offset + 8);
    const data = buffer.subarray(offset + 8, offset + 8 + length);
    if (type === 'IHDR') {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      bitDepth = data[8];
      colorType = data[9];
      if (data[12] !== 0) throw new Error('interlaced PNG unsupported');
    } else if (type === 'IDAT') {
      idat.push(data);
    }
    offset += 12 + length;
  }
  const channels = colorType === 6 ? 4 : colorType === 2 ? 3 : 1;
  if (bitDepth !== 8 || ![1, 3, 4].includes(channels)) {
    throw new Error(
      `unsupported PNG format (bitDepth=${bitDepth}, colorType=${colorType})`,
    );
  }
  const raw = zlib.inflateSync(Buffer.concat(idat));
  const stride = width * channels;
  const pixels = Buffer.alloc(width * height * channels);
  let pos = 0;
  for (let y = 0; y < height; y += 1) {
    const filter = raw[pos];
    pos += 1;
    const rowStart = y * stride;
    for (let x = 0; x < stride; x += 1) {
      const value = raw[pos + x];
      const left = x >= channels ? pixels[rowStart + x - channels] : 0;
      const up = y > 0 ? pixels[rowStart - stride + x] : 0;
      const upLeft =
        y > 0 && x >= channels ? pixels[rowStart - stride + x - channels] : 0;
      let predictor = 0;
      if (filter === 1) predictor = left;
      else if (filter === 2) predictor = up;
      else if (filter === 3) predictor = Math.floor((left + up) / 2);
      else if (filter === 4) {
        const p = left + up - upLeft;
        const pa = Math.abs(p - left);
        const pb = Math.abs(p - up);
        const pc = Math.abs(p - upLeft);
        predictor = pa <= pb && pa <= pc ? left : pb <= pc ? up : upLeft;
      }
      pixels[rowStart + x] = (value + predictor) & 0xff;
    }
    pos += stride;
  }
  return { width, height, channels, pixels };
}

function diffRatio(a, b) {
  if (
    a.width !== b.width ||
    a.height !== b.height ||
    a.channels !== b.channels
  ) {
    return 1;
  }
  let different = 0;
  const total = a.pixels.length;
  for (let i = 0; i < total; i += 1) {
    if (Math.abs(a.pixels[i] - b.pixels[i]) > 8) different += 1;
  }
  return different / total;
}

requireRuntime();
run('pnpm', ['host:bundle:copy']);
run(
  'xcodebuild',
  [
    '-workspace',
    'LynxpoHost.xcworkspace',
    '-scheme',
    'LynxpoHost',
    '-configuration',
    'Debug',
    '-sdk',
    'iphonesimulator',
    '-destination',
    'generic/platform=iOS Simulator',
    '-derivedDataPath',
    'build',
    'build',
  ],
  { cwd: workDir },
);

const udid = firstAvailableDevice();
try {
  run('xcrun', ['simctl', 'boot', udid]);
} catch {
  // Already booted (e.g. from a previous run) is fine.
}
const appPath = path.join(
  workDir,
  'build/Build/Products/Debug-iphonesimulator/LynxpoHost.app',
);
run('xcrun', ['simctl', 'install', udid, appPath]);
run('xcrun', ['simctl', 'launch', udid, 'org.lynxpo.host']);
// Give the host a moment to render its first frame.
await new Promise((resolve) => setTimeout(resolve, 3000));
const shotPath = path.join('/tmp', `strata-screenshot-${process.pid}.png`);
run('xcrun', ['simctl', 'io', udid, 'screenshot', shotPath]);
try {
  run('xcrun', ['simctl', 'shutdown', udid]);
} catch {
  // Shutdown is best-effort.
}

const goldenPath = path.join(goldenDir, shotName);
if (update) {
  mkdirSync(goldenDir, { recursive: true });
  writeFileSync(goldenPath, readFileSync(shotPath));
  console.log(`screenshot-check: golden updated -> ${goldenPath}`);
  process.exit(0);
}
if (!existsSync(goldenPath)) {
  console.error(
    'screenshot-check: no golden captured yet; run with --update on a runtime-equipped machine.',
  );
  process.exit(2);
}
const ratio = diffRatio(
  decodePng(readFileSync(goldenPath)),
  decodePng(readFileSync(shotPath)),
);
const threshold = 0.02;
console.log(
  `screenshot-check: differing-pixel ratio=${ratio.toFixed(4)} (budget ${threshold})`,
);
process.exit(ratio <= threshold ? 0 : 1);
