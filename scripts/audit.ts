#!/usr/bin/env node
// M0 / T0.2 — Static audit of every native module.
// Emits audit/modules.json: name, class guess, platforms, method surface,
// permissions referenced, view tags, LOC per language, and Java/Kotlin split.
//
// The module list is sourced from packages/modules/* (never an external list).
// Run: node scripts/audit.ts

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '..');
const modulesDir = path.join(root, 'packages/modules');
const outDir = path.join(root, 'audit');
const outFile = path.join(outDir, 'modules.json');

const SKIP_DIRS = new Set([
  'node_modules',
  'dist',
  'build',
  'Pods',
  '.turbo',
  '.gradle',
  '.git',
  'coverage',
  '.DS_Store',
]);

const PORTABLE_CLASS_A = new Set([
  'sqlite',
  'secure-store',
  'contacts',
  'image',
  'image-manipulator',
  'file-system',
  'crypto',
  'standard-web-crypto',
  'blob',
  'calendar',
  'media-library',
  'music-library',
  'health',
]);

interface MethodInfo {
  name: string;
  async: boolean;
  params: string;
  returns: string;
}

interface ModuleAudit {
  name: string;
  packageName: string;
  classGuess: 'A' | 'B' | 'C';
  classSignals: string[];
  platforms: string[];
  methods: MethodInfo[];
  methodCount: number;
  asyncCount: number;
  permissions: string[];
  viewTags: string[];
  loc: Record<string, number>;
  javaFiles: string[];
  kotlinFiles: string[];
  iosFiles: string[];
  androidStub: boolean;
  paths: {
    types: boolean;
    lynxLib: boolean;
    generatedTs: boolean;
    ios: boolean;
    android: boolean;
    spec: boolean;
  };
}

function walk(dir: string, acc: string[]): string[] {
  if (!fs.existsSync(dir)) return acc;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (SKIP_DIRS.has(entry.name)) continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(full, acc);
    else acc.push(full);
  }
  return acc;
}

function readJson<T>(file: string): T | null {
  try {
    return JSON.parse(fs.readFileSync(file, 'utf8')) as T;
  } catch {
    return null;
  }
}

function lines(file: string): number {
  try {
    const text = fs.readFileSync(file, 'utf8');
    return text.length === 0 ? 0 : text.split('\n').length;
  } catch {
    return 0;
  }
}

const METHOD_RE =
  /^\s*(?:public\s+|private\s+|protected\s+)?(\w+)\s*\(([^)]*)\)\s*:\s*([^;]+);/;

function parseMethods(dts: string): MethodInfo[] {
  if (!fs.existsSync(dts)) return [];
  const out: MethodInfo[] = [];
  for (const line of fs.readFileSync(dts, 'utf8').split('\n')) {
    if (line.trim().startsWith('//') || line.trim().startsWith('*')) continue;
    const m = METHOD_RE.exec(line);
    if (!m) continue;
    const [, name, params, returns] = m;
    out.push({
      name,
      params: params.trim(),
      returns: returns.trim(),
      async:
        /Promise/.test(returns) ||
        name.endsWith('Async') ||
        /Async\b/.test(name),
    });
  }
  return out;
}

function collectPermissions(source: string): string[] {
  const found = new Set<string>();
  const android = /android\.permission\.[A-Z_]+/g;
  const ios = /NS[A-Za-z]+UsageDescription/g;
  for (const re of [android, ios]) {
    const matches = source.match(re);
    if (matches) for (const m of matches) found.add(m);
  }
  return [...found].sort();
}

function collectViewTags(source: string): string[] {
  const found = new Set<string>();
  const re = /LYNX_LAZY_REGISTER_UI\(\s*"([^"]+)"\s*\)/g;
  const re2 = /Behavior\(\s*"([^"]+)"\s*\)/g;
  for (const r of [re, re2]) {
    let m: RegExpExecArray | null = r.exec(source);
    while (m) {
      found.add(m[1]);
      m = r.exec(source);
    }
  }
  return [...found].sort();
}

function classify(
  name: string,
  viewTags: string[],
  methodCount: number,
): { cls: 'A' | 'B' | 'C'; signals: string[] } {
  const signals: string[] = [];
  if (viewTags.length > 0) {
    signals.push(`registers ${viewTags.length} view tag(s)`);
    return { cls: 'C', signals };
  }
  if (PORTABLE_CLASS_A.has(name)) {
    signals.push('name in portable-core candidate set');
    signals.push(`${methodCount} method(s) have Rust-portable shape`);
    return { cls: 'A', signals };
  }
  signals.push('thin OS-API surface');
  return { cls: 'B', signals };
}

function auditModule(pkgDir: string): ModuleAudit {
  const name = path.basename(pkgDir);
  const pkg = readJson<{ name?: string }>(path.join(pkgDir, 'package.json'));
  const lib = readJson<{ platforms?: Record<string, unknown> }>(
    path.join(pkgDir, 'lynx.lib.json'),
  );

  const files = walk(pkgDir, []);
  const rel = (f: string) => path.relative(pkgDir, f);
  const javaFiles = files.filter((f) => f.endsWith('.java')).map(rel);
  const kotlinFiles = files.filter((f) => f.endsWith('.kt')).map(rel);
  const iosFiles = files
    .filter((f) => /(\.m|\.mm|\.h)$/.test(f))
    .filter((f) => rel(f).startsWith('ios/'))
    .map(rel);

  const loc: Record<string, number> = {};
  const extMap: Record<string, string> = {
    '.ts': 'ts',
    '.tsx': 'ts',
    '.js': 'js',
    '.m': 'objc',
    '.mm': 'objc',
    '.h': 'objc',
    '.swift': 'swift',
    '.java': 'java',
    '.kt': 'kotlin',
    '.rs': 'rust',
  };
  for (const f of files) {
    const ext = extMap[path.extname(f)];
    if (!ext) continue;
    loc[ext] = (loc[ext] ?? 0) + lines(f);
  }

  const source = files
    .filter((f) => /(\.m|\.mm|\.h|\.java|\.kt|\.swift)$/.test(f))
    .map((f) => fs.readFileSync(f, 'utf8'))
    .join('\n');
  const androidSource = files
    .filter((f) => /(\.java|\.kt)$/.test(f))
    .map((f) => fs.readFileSync(f, 'utf8'))
    .join('\n');

  const methods = parseMethods(path.join(pkgDir, 'types/index.d.ts'));
  const platforms = lib?.platforms ? Object.keys(lib.platforms) : [];
  const viewTags = collectViewTags(source);
  const permissions = collectPermissions(source);
  const { cls, signals } = classify(name, viewTags, methods.length);
  const androidStub =
    /no Android equivalent|android-unsupported|Sign in with Apple is only available|no Android equivalent/i.test(
      androidSource,
    );

  return {
    name,
    packageName: pkg?.name ?? `@lynxpo/mods-${name}`,
    classGuess: cls,
    classSignals: signals,
    platforms,
    methods,
    methodCount: methods.length,
    asyncCount: methods.filter((m) => m.async).length,
    permissions,
    viewTags,
    loc,
    javaFiles,
    kotlinFiles,
    iosFiles,
    androidStub,
    paths: {
      types: fs.existsSync(path.join(pkgDir, 'types/index.d.ts')),
      lynxLib: fs.existsSync(path.join(pkgDir, 'lynx.lib.json')),
      generatedTs: fs.existsSync(path.join(pkgDir, 'src/generated')),
      ios: fs.existsSync(path.join(pkgDir, 'ios')),
      android: fs.existsSync(path.join(pkgDir, 'android')),
      spec: fs.existsSync(path.join(pkgDir, 'spec')),
    },
  };
}

const modules = fs
  .readdirSync(modulesDir, { withFileTypes: true })
  .filter((e) => e.isDirectory())
  .filter((e) => fs.existsSync(path.join(modulesDir, e.name, 'types')))
  .map((e) => e.name)
  .sort();

const audits = modules.map((m) => auditModule(path.join(modulesDir, m)));

// Class-C views currently live in the host app, not in @lynxpo/mods-* packages.
const hostDir = path.join(root, 'packages/playground/src/host');
const hostFiles = walk(hostDir, []).filter((f) =>
  /(\.m|\.mm|\.kt|\.java|\.swift)$/.test(f),
);
const hostSource = hostFiles.map((f) => fs.readFileSync(f, 'utf8')).join('\n');
const hostViewTags = collectViewTags(hostSource);
const hostViewLoc = hostFiles.reduce<Record<string, number>>((acc, f) => {
  const ext = path.extname(f);
  const key =
    ext === '.m' || ext === '.mm' || ext === '.h' ? 'objc' : ext.slice(1);
  acc[key] = (acc[key] ?? 0) + lines(f);
  return acc;
}, {});

// Permission surface is declared at the host level today: iOS in Info.plist,
// Android via the android-permissions build plugin (literal call sites).
const infoPlist = path.join(hostDir, 'LynxpoHost/Info.plist');
const appTsx = path.join(root, 'packages/playground/src/App.tsx');
const hostPermissionSource = [
  fs.existsSync(infoPlist) ? fs.readFileSync(infoPlist, 'utf8') : '',
  fs.existsSync(appTsx) ? fs.readFileSync(appTsx, 'utf8') : '',
].join('\n');
const hostPermissions = collectPermissions(hostPermissionSource);

const summary = {
  generatedAt: new Date().toISOString(),
  moduleCount: audits.length,
  totalMethods: audits.reduce((a, m) => a + m.methodCount, 0),
  asyncMethods: audits.reduce((a, m) => a + m.asyncCount, 0),
  byClass: audits.reduce<Record<string, number>>((acc, m) => {
    acc[m.classGuess] = (acc[m.classGuess] ?? 0) + 1;
    return acc;
  }, {}),
  iosOnlyCandidates: audits.filter((m) => m.androidStub).map((m) => m.name),
  viewModuleNames: audits
    .filter((m) => m.viewTags.length > 0)
    .map((m) => m.name),
  allViewTags: hostViewTags,
  hostViews: {
    dir: path.relative(root, hostDir),
    tags: hostViewTags,
    fileCount: hostFiles.length,
    loc: hostViewLoc,
  },
  javaModules: audits.filter((m) => m.javaFiles.length > 0).map((m) => m.name),
  kotlinModules: audits
    .filter((m) => m.kotlinFiles.length > 0)
    .map((m) => m.name),
  permissions: [...new Set(audits.flatMap((m) => m.permissions))].sort(),
  hostPermissions,
};

fs.mkdirSync(outDir, { recursive: true });
fs.writeFileSync(
  outFile,
  `${JSON.stringify({ summary, modules: audits }, null, 2)}\n`,
);

console.log(
  `audit: ${summary.moduleCount} modules, ${summary.totalMethods} methods ` +
    `(${summary.asyncMethods} async), classes ${JSON.stringify(summary.byClass)}`,
);
console.log(`audit: wrote ${path.relative(root, outFile)}`);
