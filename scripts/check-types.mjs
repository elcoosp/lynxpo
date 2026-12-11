#!/usr/bin/env node
// Type-matrix proof for the codegen v2 grammar: one spec exercises every
// extended shape, then both pinned official generators must accept the
// route-specific artifacts.
//
// Usage: node scripts/check-types.mjs

import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import process from 'node:process';

const root = path.resolve(import.meta.dirname, '..');
const autolink = path.join(
  root,
  'node_modules/@lynx-js/autolink-codegen/dist/cli.js',
);
const nitrogenBin = [
  'packages/strata-nitro-haptics/node_modules/.bin/nitrogen',
  'packages/strata-nitro-secure-store/node_modules/.bin/nitrogen',
  'node_modules/.bin/nitrogen',
]
  .map((candidate) => path.join(root, candidate))
  .find((candidate) => fs.existsSync(candidate));
const nitroModules = path.join(
  root,
  'packages/strata-nitro-haptics/node_modules/react-native-nitro-modules',
);

if (!fs.existsSync(autolink)) {
  console.error(`check-types: missing ${path.relative(root, autolink)}`);
  process.exit(1);
}
if (!nitrogenBin) {
  console.error('check-types: missing nitrogen binary');
  process.exit(1);
}
if (!fs.existsSync(nitroModules)) {
  console.error(`check-types: missing ${path.relative(root, nitroModules)}`);
  process.exit(1);
}

const base = fs.mkdtempSync(path.join(os.tmpdir(), 'strata-types-'));
const out = path.join(base, 'out');
const spec = path.join(base, 'matrix.spec.ts');

fs.writeFileSync(
  spec,
  `/** @module matrix @platforms ios,android @class B */
export interface MatrixSpec {
  /** @thread js @sync */
  array(): string[];
  /** @thread js @sync */
  record(): Record<string, unknown>;
  /** @thread js @sync */
  unknownValue(): unknown;
  /** @thread js @sync */
  nullable(): string | null;
  /** @thread js @async */
  promiseVoid(): Promise<void>;
  /** @thread js @sync */
  map(): Map<string, string>;
  /** @thread js @async */
  nullableRecord(): Promise<Record<string, unknown> | null>;
  /** @thread js @sync */
  nestedArray(): string[][];
  /** @thread js @sync */
  arrayRecord(): Record<string, unknown>[];
  /** @thread js @sync */
  unionLiteral(): 'a' | 'b' | null;
  /** @thread js @sync */
  takes(value: string | null): void;
}
`,
);

try {
  execFileSync(
    'cargo',
    ['run', '-q', '-p', 'strata-codegen', '--', 'generate', spec, '--out', out],
    { cwd: root, stdio: 'inherit' },
  );

  fs.mkdirSync(path.join(out, 'node_modules'), { recursive: true });
  fs.symlinkSync(
    nitroModules,
    path.join(out, 'node_modules/react-native-nitro-modules'),
    'dir',
  );

  execFileSync(process.execPath, [autolink, '--root', out], {
    cwd: out,
    stdio: 'inherit',
  });

  execFileSync(
    nitrogenBin,
    [
      '.',
      '--out',
      path.join(base, 'nitrogen'),
      '--config',
      path.join(out, 'nitro.json'),
    ],
    { cwd: out, stdio: 'inherit' },
  );

  const types = fs.readFileSync(path.join(out, 'types/index.d.ts'), 'utf8');
  const nitro = fs.readFileSync(
    path.join(out, 'nitro/MatrixModule.nitro.ts'),
    'utf8',
  );
  for (const needle of [
    'record(): Record<string, unknown>;',
    'unknownValue(): unknown;',
    'nullableRecord(): Promise<any>;',
  ]) {
    if (!types.includes(needle)) {
      throw new Error(`Lynx types missing \`${needle}\``);
    }
  }
  for (const needle of [
    'record(): Record<string, string | number | boolean | null>;',
    'unknownValue(): Record<string, string | number | boolean | null>;',
    'map(): Record<string, string>;',
    'unionLiteral(): MatrixUnionLiteralReturn | null;',
  ]) {
    if (!nitro.includes(needle)) {
      throw new Error(`Nitro spec missing \`${needle}\``);
    }
  }

  console.log('check-types: codegen v2 matrix accepted by both generators');
} finally {
  fs.rmSync(base, { recursive: true, force: true });
}
