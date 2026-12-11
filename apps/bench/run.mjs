#!/usr/bin/env node

import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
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

let total = 0;
for (const spec of specs) {
  const packageDir = path.join(
    root,
    `packages/strata-nitro-${spec.moduleName}`,
  );
  if (!existsSync(packageDir)) {
    console.error(`bench: no Nitro package for ${spec.moduleName}; skipping`);
    continue;
  }
  const sources = walk(packageDir)
    .filter((file) => file.endsWith('.swift') || file.endsWith('.kt'))
    .map((file) => ({ file, source: readFileSync(file, 'utf8') }));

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
execFileSync(
  'cargo',
  [
    'run',
    '-p',
    'strata-bench',
    '--release',
    '--',
    '--out',
    baseline,
    '--main-hop',
    String(total),
  ],
  { cwd: root, stdio: 'inherit' },
);
