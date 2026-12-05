#!/usr/bin/env node
// Compile proof for generated haptics shims (M1 T1.2):
// spec -> strata-codegen -> official lynx-autolink-codegen -> ObjC/Java syntax.
//
// The shims target Lynx headers that only exist inside a host app, so this
// script generates minimal protocol/class stubs and compiles against the real
// iOS SDK and Android platform jar. It proves the generated glue implements the
// official spec interfaces; it does not link a host.
//
// Usage: node scripts/check-glue.mjs [--ios|--android]

import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readdirSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const root = path.resolve(new URL('..', import.meta.url).pathname);
const only = process.argv.slice(2);
const base = mkdtempSync(path.join(os.tmpdir(), 'strata-glue-'));

function run(command, args, options = {}) {
  process.stdout.write(`\n$ ${command} ${args.join(' ')}\n`);
  return execFileSync(command, args, {
    stdio: 'inherit',
    cwd: root,
    ...options,
  });
}

function write(relative, contents) {
  const file = path.join(base, relative);
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, contents);
}

const generated = () =>
  run('cargo', [
    'run',
    '-q',
    '-p',
    'strata-codegen',
    '--',
    'packages/modules/haptics/spec/haptics.spec.ts',
    '--out',
    base,
  ]);
const autolink = () =>
  run(path.join(root, 'node_modules/.bin/lynx-autolink-codegen'), [
    '--root',
    base,
  ]);

function checkIos() {
  if (process.platform !== 'darwin') {
    throw new Error('iOS glue check requires macOS');
  }
  write(
    'stubs/Lynx/LynxModule.h',
    '#import <Foundation/Foundation.h>\n' +
      '@protocol LynxModule <NSObject>\n@end\n' +
      '#define LynxNativeModule(module_name) class LynxNativeModuleMarker;\n',
  );
  const sdk = execFileSync(
    'xcrun',
    ['--sdk', 'iphonesimulator', '--show-sdk-path'],
    {
      encoding: 'utf8',
    },
  ).trim();
  run('clang', [
    '-fsyntax-only',
    '-fobjc-arc',
    '-target',
    'arm64-apple-ios15.0-simulator',
    '-isysroot',
    sdk,
    '-I',
    path.join(base, 'stubs'),
    '-I',
    path.join(base, 'glue/ios'),
    '-I',
    path.join(base, 'ios/src/generated'),
    path.join(base, 'glue/ios/HapticsModule.m'),
  ]);
}

function checkAndroid() {
  const sdk = process.env.ANDROID_HOME ?? process.env.ANDROID_SDK_ROOT;
  if (!sdk) {
    throw new Error('ANDROID_HOME is not set');
  }
  write(
    'jstubs/androidx/annotation/Nullable.java',
    'package androidx.annotation;\npublic @interface Nullable {}\n',
  );
  write(
    'jstubs/com/lynx/jsbridge/LynxMethod.java',
    'package com.lynx.jsbridge;\npublic @interface LynxMethod {}\n',
  );
  write(
    'jstubs/com/lynx/jsbridge/LynxNativeModule.java',
    'package com.lynx.jsbridge;\npublic @interface LynxNativeModule { String name(); }\n',
  );
  write(
    'jstubs/com/lynx/tasm/behavior/LynxContext.java',
    'package com.lynx.tasm.behavior;\n' +
      'public class LynxContext {\n' +
      '  public Object getSystemService(String name) { return null; }\n' +
      '}\n',
  );
  write(
    'jstubs/com/lynx/jsbridge/LynxContextModule.java',
    'package com.lynx.jsbridge;\n' +
      'import com.lynx.tasm.behavior.LynxContext;\n' +
      'public abstract class LynxContextModule {\n' +
      '  protected final LynxContext mContext;\n' +
      '  protected LynxContextModule(LynxContext context) { this.mContext = context; }\n' +
      '}\n',
  );
  const platforms = path.join(sdk, 'platforms');
  const jars = readdirSync(platforms)
    .filter((name) => name.startsWith('android-'))
    .sort((a, b) => a.localeCompare(b, undefined, { numeric: true }))
    .map((name) => path.join(platforms, name, 'android.jar'));
  const jar = jars.at(-1);
  const stubs = path.join(base, 'jstubs');
  const javaSources = readdirSync(stubs, { recursive: true })
    .filter((name) => String(name).endsWith('.java'))
    .map((name) => path.join(stubs, String(name)));
  run('javac', [
    '-source',
    '8',
    '-target',
    '8',
    '-nowarn',
    '-cp',
    jar,
    '-d',
    path.join(base, 'jout'),
    ...javaSources,
    path.join(
      base,
      'android/src/main/java/com/strata/haptics/generated/HapticsSpec.java',
    ),
    path.join(base, 'glue/android/com/strata/haptics/HapticsModule.java'),
  ]);
}

generated();
autolink();
if (only.length === 0 || only.includes('--ios')) checkIos();
if (only.length === 0 || only.includes('--android')) checkAndroid();
console.log('\nGLUE COMPILE OK');
