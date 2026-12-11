#!/usr/bin/env node

import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '../..');
const baseline = path.join(root, 'bench/baseline.json');

const MAIN_DISPATCH = [
  /DispatchQueue\.main/,
  /\.main\.(?:async|sync)/,
  /MainScope\(/,
  /runOnUiThread/,
  /Looper\.getMainLooper/,
  /Dispatchers\.Main/,
];

function walk(dir) {
  if (!existsSync(dir)) return [];
  const files = [];
  for (const entry of readdirSync(dir)) {
    if (entry === 'node_modules' || entry === 'build' || entry === '.gradle')
      continue;
    const full = path.join(dir, entry);
    const stat = statSync(full);
    if (stat.isDirectory()) files.push(...walk(full));
    else files.push(full);
  }
  return files;
}

function matching(text, start, open, close) {
  let depth = 0;
  for (let i = start; i < text.length; i += 1) {
    if (text[i] === open) depth += 1;
    else if (text[i] === close) {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  return -1;
}

function bodyOf(source, name) {
  const signature = new RegExp(`\\b(?:func|fun)\\s+${name}\\s*\\(`);
  const match = signature.exec(source);
  if (!match) return null;

  const openParen = source.indexOf('(', match.index);
  const closeParen = matching(source, openParen, '(', ')');
  if (closeParen < 0) return null;

  const lineEnd = source.indexOf('\n', closeParen + 1);
  const line = source.slice(
    closeParen + 1,
    lineEnd < 0 ? source.length : lineEnd,
  );
  const brace = line.indexOf('{');
  if (brace >= 0) {
    const start = closeParen + 1 + brace;
    const end = matching(source, start, '{', '}');
    return end < 0 ? null : source.slice(start, end + 1);
  }
  const equals = line.indexOf('=');
  if (equals >= 0) return line.slice(equals);

  if (line.trim() === '' && lineEnd >= 0) {
    let i = lineEnd + 1;
    while (source[i] === ' ' || source[i] === '\t' || source[i] === '\r')
      i += 1;
    if (source[i] === '{') {
      const end = matching(source, i, '{', '}');
      return end < 0 ? null : source.slice(i, end + 1);
    }
  }
  return null;
}

function countIn(source, name, file) {
  const body = bodyOf(source, name);
  if (body === null) return null;
  let hops = 0;
  for (const token of MAIN_DISPATCH) {
    hops += body.match(new RegExp(token.source, 'g'))?.length ?? 0;
  }
  if (hops > 0) console.error(`  ${file}: ${name} -> ${hops}`);
  return hops;
}

const specFiles = walk(path.join(root, 'packages')).filter(
  (file) => file.endsWith('.spec.ts') && file.includes('/spec/'),
);
const specs = specFiles.map((file) => {
  const moduleName = path.basename(file, '.spec.ts');
  const source = readFileSync(file, 'utf8');
  const methods = [];
  const pattern = /\/\*\*([\s\S]*?)\*\/\s*([A-Za-z_]\w*)\s*\(/g;
  for (const match of source.matchAll(pattern)) {
    if (/@thread\s+js\b/.test(match[1])) methods.push(match[2]);
  }
  return { file, moduleName, methods };
});

const checkMode = process.argv.includes('--check');

let total = 0;
for (const spec of specs) {
  // Implementations may live in the standalone Nitro reference package
  // (M1 pilots) or in the module's generated glue dirs (post-migration).
  const candidateDirs = [
    path.join(root, `packages/strata-nitro-${spec.moduleName}`),
    path.join(root, `packages/modules/${spec.moduleName}/glue`),
    path.join(root, `packages/modules/${spec.moduleName}/ios`),
    path.join(root, `packages/modules/${spec.moduleName}/android`),
  ].filter((dir) => existsSync(dir));
  const sources = candidateDirs
    .flatMap((dir) => walk(dir))
    .filter((file) => file.endsWith('.swift') || file.endsWith('.kt'))
    .filter((file) => !file.includes('/generated/'))
    .map((file) => ({ file, source: readFileSync(file, 'utf8') }));
  if (sources.length === 0) {
    console.error(
      `bench: no native impl sources for ${spec.moduleName}; skipping`,
    );
    continue;
  }

  for (const method of spec.methods) {
    let found = false;
    for (const { file, source } of sources) {
      const hops = countIn(source, method, path.relative(root, file));
      if (hops === null) continue;
      found = true;
      total += hops;
      break;
    }
    if (!found) {
      console.error(
        `bench: no implementation found for ${spec.moduleName}.${method}()`,
      );
      process.exitCode = 1;
    }
  }
}

if (process.exitCode) process.exit(process.exitCode);

console.error(`bench: static main-hop count for @thread js = ${total}`);

const outPath = checkMode
  ? path.join(os.tmpdir(), `strata-bench-check-${process.pid}.json`)
  : baseline;
execFileSync(
  'cargo',
  [
    'run',
    '-p',
    'strata-bench',
    '--release',
    '--',
    '--out',
    outPath,
    '--main-hop',
    String(total),
  ],
  { cwd: root, stdio: 'inherit' },
);

if (checkMode) {
  const committed = JSON.parse(readFileSync(baseline, 'utf8'));
  const measured = JSON.parse(readFileSync(outPath, 'utf8'));
  let failed = false;
  for (const [name, metric] of Object.entries(committed.metrics)) {
    const next = measured.metrics?.[name];
    if (!next) {
      console.error(`bench:check FAIL ${name}: missing from measured output`);
      failed = true;
      continue;
    }
    if (metric.kind === 'static-scan') {
      const ok = next.value === metric.value;
      console.log(
        `bench:check ${ok ? 'PASS' : 'FAIL'} ${name}: ${next.value} (baseline ${metric.value})`,
      );
      if (!ok) failed = true;
    } else {
      // Regression = >20% relative growth AND >1 unit (ns/op) absolute:
      // sub-nanosecond metrics (empty_call ~0.3) are timer-noise dominated.
      const ok = !(
        next.value > metric.value * 1.2 && next.value - metric.value > 1.0
      );
      console.log(
        `bench:check ${ok ? 'PASS' : 'FAIL'} ${name}: ${next.value} vs baseline ${metric.value} (+20% budget)`,
      );
      if (!ok) failed = true;
    }
  }
  process.exit(failed ? 1 : 0);
}
