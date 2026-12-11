#!/usr/bin/env node
/**
 * Compile `strata.config.ts` (valibot-validated) down to the
 * `strata.config.json` machine layer consumed by `strata-prebuild`.
 *
 * Usage:
 *   node scripts/gen-config.mjs           # rewrite strata.config.json
 *   node scripts/gen-config.mjs --check   # fail on drift (gate)
 */
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import process from 'node:process';
import * as v from 'valibot';

const root = path.resolve(import.meta.dirname, '..');
const jsonPath = path.join(root, 'strata.config.json');
const check = process.argv.includes('--check');

const { StrataConfigSchema, config } = await import(
  path.join(root, 'strata.config.ts')
);
const parsed = v.parse(StrataConfigSchema, config);
const generated = `${JSON.stringify(parsed, null, 2)}\n`;

if (check) {
  const committed = readFileSync(jsonPath, 'utf8');
  if (committed !== generated) {
    console.error(
      'gen-config: strata.config.json drifts from strata.config.ts',
    );
    console.error('Run `pnpm config:gen` to refresh.');
    process.exit(1);
  }
  console.log('gen-config: strata.config.json in sync');
} else {
  writeFileSync(jsonPath, generated);
  console.log('gen-config: wrote strata.config.json');
}
