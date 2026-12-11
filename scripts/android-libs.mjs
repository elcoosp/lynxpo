#!/usr/bin/env node
/**
 * Android cdylib build + size budgets (M5 remainder).
 *
 * Usage:
 *   node scripts/android-libs.mjs build    # cargo-ndk build all m-* cores (arm64-v8a, release)
 *   node scripts/android-libs.mjs record   # write bench/android-libs.json from built .so sizes
 *   node scripts/android-libs.mjs check    # fail if any .so exceeds baseline + 10%
 *
 * Requires cargo-ndk (`cargo install cargo-ndk`) and an Android NDK
 * (`~/Library/Android/sdk/ndk/*` or $ANDROID_NDK_HOME). Built
 * artifacts land in bench/android-libs/ (gitignored); only the size
 * baseline is committed.
 */
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';

const root = path.resolve(import.meta.dirname, '..');
const targetDir = path.join(root, 'target/aarch64-linux-android/release');
const outDir = path.join(root, 'bench/android-libs/arm64-v8a');
const baselinePath = path.join(root, 'bench/android-libs.json');

const CRATES = [
  'strata-m-secure-store',
  'strata-m-sqlite',
  'strata-m-crypto',
  'strata-m-contacts',
  'strata-m-file-system',
  'strata-m-image',
  'strata-m-image-manipulator',
  'strata-m-standard-web-crypto',
  'strata-m-blob',
  'strata-m-calendar',
  'strata-m-media-library',
  'strata-m-music-library',
  'strata-m-health',
  'strata-m-barometer',
  'strata-m-pedometer',
  'strata-m-magnetometer',
  'strata-m-light-sensor',
  'strata-m-device-motion',
  'strata-m-local-notifications',
  'strata-m-audio-recorder',
  'strata-m-age-range',
  'strata-m-hinge',
];

const soName = (crate) => `lib${crate.replaceAll('-', '_')}.so`;

function build() {
  const args = [
    'ndk',
    '-t',
    'arm64-v8a',
    '-o',
    outDir,
    'build',
    '--release',
    ...CRATES.flatMap((crate) => ['-p', crate]),
  ];
  console.log(`$ cargo ${args.join(' ')}`);
  execFileSync('cargo', args, { cwd: root, stdio: 'inherit' });
}

function collectSizes() {
  const sizes = {};
  for (const crate of CRATES) {
    const name = soName(crate);
    const built = path.join(targetDir, name);
    const copied = path.join(outDir, name);
    const source = fs.existsSync(copied) ? copied : built;
    if (!fs.existsSync(source)) {
      throw new Error(
        `missing built library for ${crate}: ${name} (run build first)`,
      );
    }
    sizes[crate] = fs.statSync(source).size;
  }
  return sizes;
}

function record() {
  const sizes = collectSizes();
  const sorted = Object.fromEntries(
    Object.entries(sizes).sort(([a], [b]) => a.localeCompare(b)),
  );
  fs.mkdirSync(path.dirname(baselinePath), { recursive: true });
  fs.writeFileSync(baselinePath, `${JSON.stringify(sorted, null, 2)}\n`);
  console.log(
    `android-libs: recorded ${Object.keys(sorted).length} sizes to bench/android-libs.json`,
  );
}

function check() {
  if (!fs.existsSync(baselinePath)) {
    console.error('android-libs: no baseline (run record first)');
    process.exit(1);
  }
  const baseline = JSON.parse(fs.readFileSync(baselinePath, 'utf8'));
  const current = collectSizes();
  const failures = [];
  for (const crate of CRATES) {
    const limit = baseline[crate];
    const actual = current[crate];
    if (limit === undefined) {
      failures.push(`${crate}: no baseline entry`);
    } else if (actual > Math.ceil(limit * 1.1)) {
      failures.push(`${crate}: ${actual}B exceeds budget ${limit}B (+10%)`);
    }
  }
  if (failures.length > 0) {
    console.error('android-libs: size budget failures:');
    for (const failure of failures) console.error(`  - ${failure}`);
    process.exit(1);
  }
  console.log(
    `android-libs: ${CRATES.length} libraries within +10% size budgets`,
  );
}

const mode = process.argv[2] ?? 'build';
if (mode === 'build') build();
else if (mode === 'record') record();
else if (mode === 'check') check();
else {
  console.error('usage: android-libs.mjs <build|record|check>');
  process.exit(2);
}
