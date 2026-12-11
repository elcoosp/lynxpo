#!/usr/bin/env node
// Builds and launches the Strata Nitro host with the haptics and secure-store
// spike modules. Usage: node scripts/host-nitro.mjs --ios|--android [--build-only]

import { execFileSync, spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import path from 'node:path';

const root = path.resolve(new URL('..', import.meta.url).pathname);
const host = path.join(root, 'apps/nitro-host');
const iosBundleId = 'org.reactjs.native.example.NitroHost';
const androidPackage = 'com.nitrohost';
const androidActivity = '.MainActivity';
const supportedAndroidAbis = new Set(['arm64-v8a', 'x86_64']);

const args = process.argv.slice(2);
const platforms = new Set();
for (const arg of args) {
  if (arg === '--ios') platforms.add('ios');
  else if (arg === '--android') platforms.add('android');
}
const buildOnly = args.includes('--build-only');

if (platforms.size === 0) {
  console.error('host-nitro: pass --ios and/or --android');
  process.exit(1);
}

function run(command, commandArgs, options = {}) {
  process.stdout.write(`\n$ ${command} ${commandArgs.join(' ')}\n`);
  return execFileSync(command, commandArgs, {
    stdio: 'inherit',
    cwd: root,
    ...options,
  });
}

function capture(command, commandArgs, options = {}) {
  return execFileSync(command, commandArgs, {
    encoding: 'utf8',
    cwd: root,
    ...options,
  }).trim();
}

function buildNativeLibraries() {
  run('bash', [path.join(root, 'scripts/build-nitro-secure-store.sh')]);
}

function bootIosSimulator() {
  const devices = JSON.parse(
    capture('xcrun', ['simctl', 'list', 'devices', 'available', '-j']),
  );
  const candidates = Object.values(devices.devices)
    .flat()
    .filter((device) => device.isAvailable && device.name.includes('iPhone'));
  const wanted = process.env.STRATA_IOS_SIMULATOR;
  const device =
    (wanted &&
      candidates.find(
        (candidate) => candidate.udid === wanted || candidate.name === wanted,
      )) ??
    candidates.find((candidate) => candidate.state === 'Booted') ??
    candidates[0];
  if (!device) {
    throw new Error('no available iPhone simulator; install an iOS runtime');
  }
  if (device.state !== 'Booted') {
    run('xcrun', ['simctl', 'boot', device.udid]);
    run('xcrun', ['simctl', 'bootstatus', device.udid, '-b']);
  }
  return device;
}

function buildIos() {
  const derived = path.join(host, 'ios/build');
  run(
    'xcodebuild',
    [
      '-workspace',
      'NitroHost.xcworkspace',
      '-scheme',
      'NitroHost',
      '-configuration',
      'Release',
      '-sdk',
      'iphonesimulator',
      '-destination',
      'generic/platform=iOS Simulator',
      '-derivedDataPath',
      derived,
      'build',
    ],
    { cwd: path.join(host, 'ios') },
  );
  return path.join(
    derived,
    'Build/Products/Release-iphonesimulator/NitroHost.app',
  );
}

function launchIos() {
  const app = buildIos();
  if (!existsSync(app)) {
    throw new Error(`missing iOS app at ${app}`);
  }
  const device = bootIosSimulator();
  run('xcrun', ['simctl', 'install', device.udid, app]);
  run('xcrun', [
    'simctl',
    'launch',
    '--terminate-running-process',
    device.udid,
    iosBundleId,
  ]);
  process.stdout.write(`launched ${iosBundleId} on ${device.name}\n`);
}

function ensureAndroidDevice(sdk) {
  const adb = path.join(sdk, 'platform-tools/adb');
  const devices = capture(adb, ['devices'])
    .split('\n')
    .slice(1)
    .filter(Boolean);
  const connected = devices.find((line) => line.endsWith('\tdevice'));
  if (connected) {
    return adb;
  }
  const emulator = path.join(sdk, 'emulator/emulator');
  const avds = capture(emulator, ['-list-avds']).split('\n').filter(Boolean);
  if (avds.length === 0) {
    throw new Error('no connected Android device and no AVD available');
  }
  const avd = process.env.STRATA_AVD ?? avds[0];
  const child = spawn(
    emulator,
    ['-avd', avd, '-no-window', '-no-audio', '-no-boot-anim', '-no-snapshot'],
    { detached: true, stdio: 'ignore' },
  );
  child.unref();
  run(adb, ['wait-for-device']);
  for (let attempt = 0; attempt < 60; attempt++) {
    if (capture(adb, ['shell', 'getprop', 'sys.boot_completed']) === '1') {
      return adb;
    }
    execFileSync('sleep', ['10']);
  }
  throw new Error('Android emulator did not boot');
}

function androidAbi(adb) {
  const abi = capture(adb, ['shell', 'getprop', 'ro.product.cpu.abi']);
  if (!supportedAndroidAbis.has(abi)) {
    throw new Error(
      `unsupported Android ABI ${abi}; supported: ${[...supportedAndroidAbis].join(', ')}`,
    );
  }
  return abi;
}

function buildAndroid(abi) {
  run(
    './gradlew',
    [':app:assembleRelease', `-PreactNativeArchitectures=${abi}`],
    { cwd: path.join(host, 'android') },
  );
  return path.join(
    host,
    'android/app/build/outputs/apk/release/app-release.apk',
  );
}

function launchAndroid() {
  const sdk = process.env.ANDROID_HOME ?? process.env.ANDROID_SDK_ROOT;
  if (!sdk) {
    throw new Error('ANDROID_HOME is not set');
  }
  const adb = ensureAndroidDevice(sdk);
  const abi = androidAbi(adb);
  const apk = buildAndroid(abi);
  if (!existsSync(apk)) {
    throw new Error(`missing Android APK at ${apk}`);
  }
  run(adb, ['install', '-r', apk]);
  run(adb, ['shell', 'am', 'force-stop', androidPackage]);
  run(adb, [
    'shell',
    'am',
    'start',
    '-n',
    `${androidPackage}/${androidActivity}`,
  ]);
  process.stdout.write(`launched ${androidPackage} (${abi})\n`);
}

try {
  buildNativeLibraries();
  if (platforms.has('ios')) {
    if (buildOnly) {
      buildIos();
    } else {
      launchIos();
    }
  }
  if (platforms.has('android')) {
    if (buildOnly) {
      buildAndroid(process.env.STRATA_ANDROID_ABI ?? 'arm64-v8a,x86_64');
    } else {
      launchAndroid();
    }
  }
} catch (error) {
  console.error(`host-nitro: ${error.message}`);
  process.exit(1);
}
