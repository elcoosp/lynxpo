#!/usr/bin/env node
// Local native proof for the Rust secure-store core (M1 T1.3):
// - iOS simulator: Swift glue -> cbindgen header/module map -> C-ABI staticlib
// - Android emulator/device: Java JNI binding -> cdylib
//
// Requires: Xcode + a bootable simulator (macOS), ANDROID_HOME + NDK + adb.
// Usage: node scripts/check-native-rust.mjs [--ios|--android]

import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdtempSync, readdirSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const root = path.resolve(new URL('..', import.meta.url).pathname);
const crate = path.join(root, 'crates/strata-m-secure-store');
const targetIos = 'aarch64-apple-ios-sim';
const targetAndroid = 'aarch64-linux-android';
const only = process.argv.slice(2);

function run(command, args, options = {}) {
  process.stdout.write(`\n$ ${command} ${args.join(' ')}\n`);
  return execFileSync(command, args, {
    stdio: 'inherit',
    cwd: root,
    ...options,
  });
}

function capture(command, args) {
  return execFileSync(command, args, { encoding: 'utf8', cwd: root }).trim();
}

function latest(directory, filter = () => true) {
  return readdirSync(directory)
    .filter(filter)
    .sort((a, b) => a.localeCompare(b, undefined, { numeric: true }))
    .at(-1);
}

function checkIos() {
  if (process.platform !== 'darwin') {
    throw new Error('iOS simulator check requires macOS');
  }
  run('cargo', [
    'build',
    '-p',
    'strata-m-secure-store',
    '--release',
    '--target',
    targetIos,
  ]);
  const sdk = capture('xcrun', ['--sdk', 'iphonesimulator', '--show-sdk-path']);
  const bin = path.join(
    mkdtempSync(path.join(os.tmpdir(), 'strata-ios-')),
    'strata-smoke',
  );
  run('swiftc', [
    '-target',
    'arm64-apple-ios15.0-simulator',
    '-sdk',
    sdk,
    '-I',
    path.join(crate, 'include'),
    '-L',
    path.join(root, 'target', targetIos, 'release'),
    '-lstrata_m_secure_store',
    path.join(crate, 'native/ios/Smoke.swift'),
    '-o',
    bin,
  ]);
  run('codesign', ['-s', '-', '--force', bin]);

  const devices = JSON.parse(
    capture('xcrun', ['simctl', 'list', 'devices', 'available', '-j']),
  );
  const candidates = Object.values(devices.devices)
    .flat()
    .filter((device) => device.name.includes('iPhone'));
  const device =
    candidates.find((candidate) => candidate.state === 'Booted') ??
    candidates[0];
  if (!device) {
    throw new Error('no available iPhone simulator; install an iOS runtime');
  }
  if (device.state !== 'Booted') {
    run('xcrun', ['simctl', 'boot', device.udid]);
    run('xcrun', ['simctl', 'bootstatus', device.udid, '-b']);
  }
  run('xcrun', ['simctl', 'spawn', device.udid, bin]);
}

function ensureAndroidDevice(sdk) {
  const adb = path.join(sdk, 'platform-tools/adb');
  const devices = capture(adb, ['devices'])
    .split('\n')
    .slice(1)
    .filter(Boolean);
  if (devices.some((line) => line.endsWith('\tdevice'))) {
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
    const booted =
      capture(adb, ['shell', 'getprop', 'sys.boot_completed']) === '1';
    if (booted) return adb;
    execFileSync('sleep', ['10']);
  }
  throw new Error('Android emulator did not boot');
}

function checkAndroid() {
  const sdk = process.env.ANDROID_HOME ?? process.env.ANDROID_SDK_ROOT;
  if (!sdk) {
    throw new Error('ANDROID_HOME is not set');
  }
  const ndk = latest(path.join(sdk, 'ndk'));
  if (!ndk) throw new Error('no NDK installed');
  const ndkRoot = path.join(sdk, 'ndk', ndk);
  const host = readdirSync(path.join(ndkRoot, 'toolchains/llvm/prebuilt'))[0];
  const linker = path.join(
    ndkRoot,
    'toolchains/llvm/prebuilt',
    host,
    'bin/aarch64-linux-android24-clang',
  );
  run(
    'cargo',
    [
      'build',
      '-p',
      'strata-m-secure-store',
      '--release',
      '--target',
      targetAndroid,
    ],
    {
      env: {
        ...process.env,
        CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER: linker,
        CC_aarch64_linux_android: linker,
      },
    },
  );

  const androidJar = path.join(
    sdk,
    'platforms',
    latest(path.join(sdk, 'platforms')),
    'android.jar',
  );
  const work = mkdtempSync(path.join(os.tmpdir(), 'strata-android-'));
  const classes = path.join(work, 'classes');
  const dex = path.join(work, 'dex');
  const jar = path.join(work, 'strata.jar');
  execFileSync('mkdir', ['-p', classes, dex]);

  const sources = [];
  const walk = (directory) => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const full = path.join(directory, entry.name);
      if (entry.isDirectory()) walk(full);
      else if (entry.name.endsWith('.java')) sources.push(full);
    }
  };
  walk(path.join(crate, 'native/android'));
  run('javac', ['-source', '8', '-target', '8', '-d', classes, ...sources]);
  const d8 = path.join(
    sdk,
    'build-tools',
    latest(path.join(sdk, 'build-tools')),
    'd8',
  );
  const classFiles = readdirSync(
    path.join(classes, 'com/strata/securestore'),
  ).map((name) => path.join(classes, 'com/strata/securestore', name));
  run(d8, [
    '--lib',
    androidJar,
    '--min-api',
    '24',
    '--output',
    dex,
    ...classFiles,
  ]);
  run('zip', ['-q', jar, 'classes.dex'], { cwd: dex });

  const adb = ensureAndroidDevice(sdk);
  run(adb, ['push', jar, '/data/local/tmp/strata.jar']);
  run(adb, [
    'push',
    path.join(
      root,
      'target',
      targetAndroid,
      'release/libstrata_m_secure_store.so',
    ),
    '/data/local/tmp/libstrata_m_secure_store.so',
  ]);
  run(adb, [
    'shell',
    'CLASSPATH=/data/local/tmp/strata.jar',
    'app_process',
    '/system/bin',
    'com.strata.securestore.Driver',
  ]);
}

const native = path.join(crate, 'native');
if (!existsSync(native)) throw new Error(`missing ${native}`);
if (only.length === 0 || only.includes('--ios')) checkIos();
if (only.length === 0 || only.includes('--android')) checkAndroid();
