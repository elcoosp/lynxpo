#!/usr/bin/env node
// Compile proof for generated native shims (M1 T1.2):
// spec -> strata-codegen -> official lynx-autolink-codegen -> ObjC/Swift/Java/Kotlin.
//
// The shims target Lynx/Nitro/android headers that only exist inside a host
// app, so this script generates minimal protocol/class stubs and compiles
// against the real iOS SDK, Android platform jar and the Rust C-ABI headers.
// It proves the generated glue implements the official spec interfaces; it does
// not link a host.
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

function generate(spec, out) {
  run('cargo', ['run', '-q', '-p', 'strata-codegen', '--', spec, '--out', out]);
  run(path.join(root, 'node_modules/.bin/lynx-autolink-codegen'), [
    '--root',
    out,
  ]);
}

const haptics = path.join(base, 'haptics');
const secureStore = path.join(base, 'secure-store');
const secureInclude = path.join(root, 'crates/strata-m-secure-store/include');

function checkIos() {
  if (process.platform !== 'darwin') {
    throw new Error('iOS glue check requires macOS');
  }
  const sdk = execFileSync(
    'xcrun',
    ['--sdk', 'iphonesimulator', '--show-sdk-path'],
    { encoding: 'utf8' },
  ).trim();
  const target = 'arm64-apple-ios15.0-simulator';

  write(
    'stubs/Lynx/LynxModule.h',
    '#import <Foundation/Foundation.h>\n' +
      '@protocol LynxModule <NSObject>\n@end\n' +
      '#define LynxNativeModule(module_name) class LynxNativeModuleMarker;\n',
  );
  run('clang', [
    '-fsyntax-only',
    '-fobjc-arc',
    '-target',
    target,
    '-isysroot',
    sdk,
    '-I',
    path.join(base, 'stubs'),
    '-I',
    path.join(haptics, 'glue/ios'),
    '-I',
    path.join(haptics, 'ios/src/generated'),
    path.join(haptics, 'glue/ios/HapticsModule.m'),
  ]);
  run('clang', [
    '-fsyntax-only',
    '-fobjc-arc',
    '-target',
    target,
    '-isysroot',
    sdk,
    '-I',
    path.join(base, 'stubs'),
    '-I',
    path.join(secureStore, 'glue/ios'),
    '-I',
    path.join(secureStore, 'ios/src/generated'),
    '-I',
    secureInclude,
    path.join(secureStore, 'glue/ios/SecureStoreModule.m'),
  ]);

  write(
    'nitro/NitroModules.swift',
    'public protocol HybridObject: AnyObject {}\n' +
      'public enum NullType { case null }\n' +
      'public final class Promise<T> {\n' +
      '  public init() {}\n' +
      '  public static func resolved(withResult result: T) -> Promise<T> { Promise() }\n' +
      '  public static func rejected(withError error: Error) -> Promise<T> { Promise() }\n' +
      '}\n',
  );
  write(
    'nitro/NitroStubsHaptics.swift',
    'import NitroModules\n\n' +
      'public enum HapticsImpactStyle { case light, medium, heavy, rigid, soft }\n' +
      'public enum HapticsNotificationKind { case success, warning, error }\n\n' +
      'public protocol HybridHapticsModuleSpec: HybridObject {\n' +
      '  func impact(style: HapticsImpactStyle) throws\n' +
      '  func notification(kind: HapticsNotificationKind) throws\n' +
      '  func selection() throws\n' +
      '  func supportsHaptics() throws -> Promise<Bool>\n' +
      '}\n',
  );
  write(
    'nitro/NitroStubsSecureStore.swift',
    'import NitroModules\n\n' +
      'public enum Variant_NullType_String {\n' +
      '  case first(NullType)\n' +
      '  case second(String)\n' +
      '}\n\n' +
      'public protocol HybridSecureStoreModuleSpec: HybridObject {\n' +
      '  func isAvailable() throws -> Bool\n' +
      '  func setItemAsync(key: String, value: String) throws -> Promise<Void>\n' +
      '  func getItemAsync(key: String) throws -> Promise<Variant_NullType_String>\n' +
      '  func deleteItemAsync(key: String) throws -> Promise<Void>\n' +
      '  func isAvailableAsync() throws -> Promise<Bool>\n' +
      '}\n',
  );
  const modulePath = path.join(base, 'nitro');
  run('swiftc', [
    '-emit-module',
    '-module-name',
    'NitroModules',
    '-emit-module-path',
    path.join(modulePath, 'NitroModules.swiftmodule'),
    '-target',
    target,
    '-sdk',
    sdk,
    path.join(modulePath, 'NitroModules.swift'),
  ]);
  run('swiftc', [
    '-typecheck',
    '-target',
    target,
    '-sdk',
    sdk,
    '-I',
    modulePath,
    '-I',
    secureInclude,
    path.join(modulePath, 'NitroStubsHaptics.swift'),
    path.join(modulePath, 'NitroStubsSecureStore.swift'),
    path.join(haptics, 'glue/nitro/HybridHapticsModule.swift'),
    path.join(secureStore, 'glue/nitro/HybridSecureStoreModule.swift'),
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
      'public class LynxContext extends android.content.ContextWrapper {\n' +
      '  public LynxContext() { super(null); }\n' +
      '  @Override public Object getSystemService(String name) { return null; }\n' +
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
      haptics,
      'android/src/main/java/com/strata/haptics/generated/HapticsModuleSpec.java',
    ),
    path.join(haptics, 'glue/android/com/strata/haptics/HapticsModule.java'),
    path.join(
      secureStore,
      'android/src/main/java/com/strata/securestore/generated/SecureStoreModuleSpec.java',
    ),
    path.join(
      secureStore,
      'glue/android/com/strata/securestore/SecureStoreBridge.java',
    ),
    path.join(
      secureStore,
      'glue/android/com/strata/securestore/SecureStoreStore.java',
    ),
    path.join(
      secureStore,
      'glue/android/com/strata/securestore/SecureStoreModule.java',
    ),
  ]);

  let kotlinc;
  try {
    kotlinc = execFileSync('which', ['kotlinc'], { encoding: 'utf8' }).trim();
  } catch {
    console.log('kotlinc not found; skipping Nitro Kotlin glue check');
    return;
  }
  write(
    'knitro/com/margelo/nitro/core/HybridObject.kt',
    'package com.margelo.nitro.core\nopen class HybridObject\n',
  );
  write(
    'knitro/com/margelo/nitro/core/NullType.kt',
    'package com.margelo.nitro.core\nenum class NullType { NULL }\n',
  );
  write(
    'knitro/com/margelo/nitro/NitroModules.kt',
    'package com.margelo.nitro\n' +
      'import android.content.Context\n' +
      'object NitroModules { var applicationContext: Context? = null }\n',
  );
  write(
    'knitro/com/margelo/nitro/core/Promise.kt',
    'package com.margelo.nitro.core\n' +
      'class Promise<T> private constructor() {\n' +
      '  companion object {\n' +
      '    fun <T> resolved(result: T): Promise<T> = Promise()\n' +
      '    fun <T> rejected(error: Throwable): Promise<T> = Promise()\n' +
      '  }\n' +
      '}\n',
  );
  write(
    'knitro/com/margelo/nitro/strata/haptics/HapticsImpactStyle.kt',
    'package com.margelo.nitro.strata.haptics\n' +
      'enum class HapticsImpactStyle { LIGHT, MEDIUM, HEAVY, RIGID, SOFT }\n',
  );
  write(
    'knitro/com/margelo/nitro/strata/haptics/HapticsNotificationKind.kt',
    'package com.margelo.nitro.strata.haptics\n' +
      'enum class HapticsNotificationKind { SUCCESS, WARNING, ERROR }\n',
  );
  write(
    'knitro/com/margelo/nitro/strata/haptics/HybridHapticsModuleSpec.kt',
    'package com.margelo.nitro.strata.haptics\n\n' +
      'import com.margelo.nitro.core.HybridObject\n' +
      'import com.margelo.nitro.core.Promise\n\n' +
      'abstract class HybridHapticsModuleSpec : HybridObject() {\n' +
      '  abstract fun impact(style: HapticsImpactStyle)\n' +
      '  abstract fun notification(kind: HapticsNotificationKind)\n' +
      '  abstract fun selection()\n' +
      '  abstract fun supportsHaptics(): Promise<Boolean>\n' +
      '}\n',
  );
  write(
    'knitro/com/margelo/nitro/strata/secure_store/HybridSecureStoreModuleSpec.kt',
    'package com.margelo.nitro.strata.secure_store\n\n' +
      'import com.margelo.nitro.core.HybridObject\n' +
      'import com.margelo.nitro.core.NullType\n' +
      'import com.margelo.nitro.core.Promise\n\n' +
      'sealed class Variant_NullType_String {\n' +
      '  class First(val value: NullType) : Variant_NullType_String()\n' +
      '  class Second(val value: String) : Variant_NullType_String()\n' +
      '}\n\n' +
      'abstract class HybridSecureStoreModuleSpec : HybridObject() {\n' +
      '  abstract fun isAvailable(): Boolean\n' +
      '  abstract fun setItemAsync(key: String, value: String): Promise<Unit>\n' +
      '  abstract fun getItemAsync(key: String): Promise<Variant_NullType_String>\n' +
      '  abstract fun deleteItemAsync(key: String): Promise<Unit>\n' +
      '  abstract fun isAvailableAsync(): Promise<Boolean>\n' +
      '}\n',
  );
  const kotlinStubs = readdirSync(path.join(base, 'knitro'), {
    recursive: true,
  })
    .filter((name) => String(name).endsWith('.kt'))
    .map((name) => path.join(base, 'knitro', String(name)));
  run(kotlinc, [
    '-cp',
    `${jar}:${path.join(base, 'jout')}`,
    '-d',
    path.join(base, 'kout'),
    ...kotlinStubs,
    path.join(haptics, 'glue/nitro/HybridHapticsModule.kt'),
    path.join(secureStore, 'glue/nitro/HybridSecureStoreModule.kt'),
  ]);
}

generate('packages/modules/haptics/spec/haptics.spec.ts', haptics);
generate(
  'packages/modules/secure-store/spec/secure-store.spec.ts',
  secureStore,
);
if (only.length === 0 || only.includes('--ios')) checkIos();
if (only.length === 0 || only.includes('--android')) checkAndroid();
console.log('\nGLUE COMPILE OK');
