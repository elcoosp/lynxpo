#!/usr/bin/env node
/**
 * Generates Nitro packages for modules that don't have one yet:
 * packages/strata-nitro-<module>/ with hybrid Swift/Kotlin
 * implementations delegating to the transplanted Lynx twins
 * (same OS-API bodies, Lynx conformance stripped), plus the RN
 * host wiring (deps + generated showcase App.tsx).
 *
 * Usage: node scripts/gen-nitro-packages.mjs [--filter <dir>] [--skip-nitrogen]
 * After generation: run `nitrogen` in each new package, add deps
 * to apps/nitro-host, pod install, build.
 */
import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';

const root = path.resolve(import.meta.dirname, '..');
const args = process.argv.slice(2);
const filterIdx = args.indexOf('--filter');
const filter = filterIdx >= 0 ? args[filterIdx + 1] : null;
const skipNitrogen = args.includes('--skip-nitrogen');

const EXISTING = new Set(['haptics', 'secure-store']);

function read(p) {
  return fs.readFileSync(path.join(root, p), 'utf8');
}
function write(p, content) {
  const full = path.join(root, p);
  fs.mkdirSync(path.dirname(full), { recursive: true });
  fs.writeFileSync(full, content);
}
function camel(dir) {
  return dir.replace(/-([a-z])/g, (_, c) => c.toUpperCase());
}
function pascal(dir) {
  const c = camel(dir);
  return c.charAt(0).toUpperCase() + c.slice(1);
}

// ---------- nitro spec parsing ----------
function parseNitroSpec(text) {
  const methods = [];
  for (const line of text.split('\n')) {
    const m = line.match(/^\s*(\w+)\((.*)\):\s*(.+);?\s*$/);
    if (!m) continue;
    const paramsRaw = m[2];
    const params = [];
    let depth = 0;
    let cur = '';
    for (const ch of paramsRaw) {
      if (ch === '<') depth++;
      if (ch === '>') depth--;
      if (ch === ',' && depth === 0) {
        params.push(cur);
        cur = '';
      } else cur += ch;
    }
    if (cur.trim()) params.push(cur);
    methods.push({
      name: m[1],
      params: params.map((p) => {
        const idx = p.indexOf(':');
        return {
          name: p.slice(0, idx).trim(),
          type: p.slice(idx + 1).trim(),
        };
      }),
      ret: m[3].trim().replace(/;$/, ''),
    });
  }
  return methods;
}

function baseType(tsType) {
  let t = tsType.trim();
  let promise = false;
  if (t.startsWith('Promise<') && t.endsWith('>')) {
    promise = true;
    t = t.slice('Promise<'.length, -1).trim();
  }
  return { promise, type: t };
}

// ---------- Swift twin transplant ----------
function transplantSwift(text) {
  let out = text;
  // strip LynxModule witness block (name/methodLookup/inits added by script)
  out = out.replace(
    /\n  @objc public static var name[\s\S]*?@objc public required init\(param: Any\) \{\n    super\.init\(\)\n  \}\n/,
    '\n',
  );
  let twinClass = null;
  const stripSpec = (list) =>
    (list ?? '')
      .split(',')
      .map((c) => c.trim())
      .filter((c) => c && !c.endsWith('Spec'));
  const declRe =
    /@objc\((\w+)\)\s*\n(?:public\s+)?final class (\w+): NSObject([^{]*)\{/;
  const declRe2 = /(?:public\s+)?final class (\w+): NSObject([^{]*)\{/;
  const applyDecl = (m, cls, rest) => {
    twinClass = cls;
    const kept = stripSpec(rest);
    return `final class _Twin${cls}: NSObject${kept.length ? ', ' + kept.join(', ') : ''} {`;
  };
  if (declRe.test(out)) {
    out = out.replace(declRe, (m, _o, cls, rest) => applyDecl(m, cls, rest));
  } else if (declRe2.test(out)) {
    out = out.replace(declRe2, (m, cls, rest) => applyDecl(m, cls, rest));
  }
  if (!twinClass) {
    const m = out.match(/final class (\w+): NSObject/);
    if (m) twinClass = m[1];
  }
  return { code: out, twinClass };
}

function parseSwiftTwinFuncs(code) {
  const funcs = new Map();
  const re =
    /(?:@objc\((\w+)(?::[^)]*)?\)\s*)?(?:public\s+|final\s+|open\s+)*func\s+(\w+)\s*\(([^)]*)\)\s*(?:throws\s*)?(?:->\s*([^{]+))?\{/g;
  let m;
  while ((m = re.exec(code))) {
    const paramsRaw = m[3].trim();
    const params = [];
    if (paramsRaw) {
      for (const part of paramsRaw.split(',')) {
        const seg = part.trim().split(/\s+/);
        const type = seg[seg.length - 1];
        const labels = seg.slice(0, -1);
        params.push({
          label: (labels[0] ?? '_').replace(/:$/, ''),
          internal: (
            (labels.length > 1 ? labels[1] : labels[0]) ?? '_'
          ).replace(/:$/, ''),
          type,
        });
      }
    }
    const entry = { params, ret: (m[4] ?? 'Void').trim(), swiftName: m[2] };
    funcs.set(m[2], entry);
    if (m[1]) funcs.set(m[1], entry);
  }
  return funcs;
}

// ---------- Kotlin/Java twin transplant ----------
function transplantAndroid(text, isKotlin) {
  let out = text;
  const lines = out.split('\n').filter((line) => {
    const t = line.trim();
    if (t.startsWith('import com.lynx.') || t.startsWith('import com.strata.'))
      return false;
    if (t.startsWith('@LynxNativeModule') || t.startsWith('@LynxMethod'))
      return false;
    return true;
  });
  out = lines.join('\n');
  out = out.replaceAll(
    'new com.lynx.react.bridge.JavaOnlyArray()',
    'Arguments.createArray()',
  );
  out = out.replaceAll('new JavaOnlyArray()', 'Arguments.createArray()');
  out = out
    .replaceAll(
      'com.lynx.react.bridge.WritableMap',
      'com.facebook.react.bridge.WritableMap',
    )
    .replaceAll(
      'com.lynx.jsbridge.Arguments',
      'com.facebook.react.bridge.Arguments',
    )
    .replaceAll(
      'com.lynx.react.bridge.WritableArray',
      'com.facebook.react.bridge.WritableArray',
    )
    .replaceAll(
      'com.lynx.react.bridge.ReadableMap',
      'com.facebook.react.bridge.ReadableMap',
    )
    .replaceAll(
      'com.lynx.react.bridge.ReadableArray',
      'com.facebook.react.bridge.ReadableArray',
    );
  out = out.replaceAll('new JavaOnlyMap()', 'Arguments.createMap()');
  out = out.replaceAll(
    'ContextUtils.getActivity(',
    'NitroContextUtils.unwrap(',
  );
  out = out.replace(/\bCallback\b/g, 'Callback');
  out = out.replace(/\bJavaOnlyMap\b/g, 'WritableMap');
  out = out.replace(/\bJavaOnlyArray\b/g, 'WritableArray');
  out = out.replaceAll(
    'com.lynx.react.bridge.JavaOnlyArray',
    'com.facebook.react.bridge.WritableArray',
  );
  out = out.replaceAll(
    'com.lynx.tasm.behavior.LynxContext',
    'android.content.Context',
  );
  if (
    !out.includes('import com.facebook.react.bridge.WritableMap') &&
    out.includes('WritableMap')
  ) {
    out = out.replace(
      /^package [^\n]+\n/m,
      (m) =>
        `${m}\nimport com.facebook.react.bridge.WritableMap${isKotlin ? '' : ';'}\n`,
    );
  }
  if (
    !out.includes('import com.facebook.react.bridge.Arguments') &&
    out.includes('Arguments.')
  ) {
    out = out.replace(
      /^package [^\n]+\n/m,
      (m) =>
        `${m}\nimport com.facebook.react.bridge.Arguments${isKotlin ? '' : ';'}\n`,
    );
  }
  if (
    !out.includes('import com.facebook.react.bridge.WritableArray') &&
    out.includes('WritableArray')
  ) {
    out = out.replace(
      /^package [^\n]+\n/m,
      (m) =>
        `${m}\nimport com.facebook.react.bridge.WritableArray${isKotlin ? '' : ';'}\n`,
    );
  }
  for (const [name, imp] of [
    ['ReadableArray', 'com.facebook.react.bridge.ReadableArray'],
    ['ReadableMap', 'com.facebook.react.bridge.ReadableMap'],
    ['Callback', 'com.facebook.react.bridge.Callback'],
  ]) {
    if (
      new RegExp(`\\b${name}\\b`).test(out) &&
      !out.includes(`import ${imp}`)
    ) {
      out = out.replace(
        /^package [^\n]+\n/m,
        (m) => `${m}\nimport ${imp}${isKotlin ? '' : ';'}\n`,
      );
    }
  }
  // strip @Override tokens
  out = out.replaceAll('@Override\n', '').replaceAll('@Override ', '');
  return out;
}

// ---------- Swift helpers ----------
const SWIFT_HELPERS = `
private func _nitroBool(_ v: Any?) -> Bool {
  if let b = v as? Bool { return b }
  if let n = v as? NSNumber { return n.boolValue }
  return false
}
private func _nitroDouble(_ v: Any?) -> Double {
  if let n = v as? NSNumber { return n.doubleValue }
  if let d = v as? Double { return d }
  if let i = v as? Int { return Double(i) }
  return 0
}
private func _nitroString(_ v: Any?) -> String {
  (v as? String) ?? ""
}
private func _nitroSanitize(_ v: Any) -> Any {
  if v is NSNull { return NSNull() }
  if let s = v as? String { return s }
  if let b = v as? Bool { return b }
  if let d = v as? Double { return d }
  if let i = v as? Int { return Double(i) }
  if let n = v as? NSNumber { return n.doubleValue }
  if let a = v as? [Any] { return a.map { _nitroSanitize($0) } }
  if let arr = v as? [String] { return arr }
  if let dict = v as? [String: Any] { return _nitroMap(dict) }
  if let dict = v as? NSDictionary {
    var out: [String: Any] = [:]
    for (k, val) in dict { out["\\(k)"] = _nitroSanitize(val) }
    return out
  }
  return "\\(v)"
}
private func _nitroMap(_ v: Any?) -> [String: Any] {
  guard let dict = v as? [String: Any] else { return [:] }
  return dict.mapValues { _nitroSanitize($0) }
}
private func _nitroMapArray(_ v: Any?) -> [[String: Any]] {
  ((v as? [Any]) ?? []).map { _nitroMap($0) }
}
private func _nitroStringArray(_ v: Any?) -> [String] {
  if let a = v as? [String] { return a }
  return ((v as? [Any]) ?? []).compactMap { $0 as? String }
}
private func _nitroDoubleArray(_ v: Any?) -> [Double] {
  ((v as? [Any]) ?? []).map { _nitroDouble($0) }
}
private func _nitroIsNull(_ v: Any?) -> Bool {
  v == nil || v is NSNull
}
`;

// ---------- per-module generation ----------
function generateModule(dir) {
  const pkgName = `strata-nitro-${dir}`;
  if (EXISTING.has(dir)) return null;
  const pascalName = pascal(dir);
  const specTypes = read(
    `packages/modules/${dir}/nitro/${pascalName}Module.nitro.ts`,
  );
  const methods = parseNitroSpec(specTypes);
  const nitroJson = read(`packages/modules/${dir}/nitro.json`);

  // Swift twin transplant
  const swiftFiles = fs
    .readdirSync(path.join(root, `packages/modules/${dir}/ios/src`))
    .filter((f) => f.endsWith('.swift'));
  if (!swiftFiles.length) throw new Error(`${dir}: no swift twin`);
  let twinCode = '';
  let twinClass = null;
  let twinFuncs = new Map();
  for (const f of swiftFiles) {
    const t = transplantSwift(read(`packages/modules/${dir}/ios/src/${f}`));
    if (t.twinClass) {
      twinClass = t.twinClass;
      const funcs = parseSwiftTwinFuncs(t.code);
      for (const [k, v] of funcs) twinFuncs.set(k, v);
    }
    twinCode += `\n${t.code}\n`;
  }
  if (!twinClass) throw new Error(`${dir}: no twin class found`);

  write(
    `packages/${pkgName}/package.json`,
    JSON.stringify(
      {
        name: `@lynxpo/${pkgName}`,
        version: '0.0.0',
        private: true,
        description: `Strata Nitro ${dir} module`,
        files: [
          'src',
          'ios',
          'android',
          'nitro',
          'nitrogen',
          'nitro.json',
          `Strata${pascalName}.podspec`,
        ],
        main: 'src/index.ts',
        types: 'src/index.ts',
        scripts: { nitrogen: 'nitrogen' },
        dependencies: { 'react-native-nitro-modules': '0.37.2' },
        devDependencies: { nitrogen: '0.37.2' },
        peerDependencies: { 'react-native': '*' },
      },
      null,
      2,
    ) + '\n',
  );
  write(`packages/${pkgName}/nitro.json`, nitroJson);
  write(`packages/${pkgName}/nitro/${pascalName}Module.nitro.ts`, specTypes);
  write(
    `packages/${pkgName}/src/index.ts`,
    `import { NitroModules } from 'react-native-nitro-modules';
import type { ${pascalName}Module } from '../nitro/${pascalName}Module.nitro';

export const ${camel(dir)} =
  NitroModules.createHybridObject<${pascalName}Module>('${pascalName}Module');

export type { ${pascalName}Module };
`,
  );
  write(
    `packages/${pkgName}/react-native.config.js`,
    `module.exports = {
  dependency: {
    platforms: {
      ios: {},
      android: {},
    },
  },
};
`,
  );
  write(
    `packages/${pkgName}/Strata${pascalName}.podspec`,
    `require 'json'

package = JSON.parse(File.read(File.join(__dir__, 'package.json')))

Pod::Spec.new do |s|
  s.name         = 'Strata${pascalName}'
  s.version      = package['version']
  s.summary      = package['description']
  s.homepage     = 'https://github.com/elcoosp/lynxpo'
  s.license      = { :type => 'Apache-2.0' }
  s.authors      = 'Strata'
  s.source       = { :path => '.' }
  s.platforms    = { :ios => min_ios_version_supported }

  s.source_files = ['ios/**/*.{swift,h,m,mm}']

  install_modules_dependencies(s)

  load 'nitrogen/generated/ios/Strata${pascalName}+autolinking.rb'
  add_nitrogen_files(s)
end
`,
  );
  // Hybrid Swift (signatures filled after nitrogen via gen step 2 marker)
  const imports = new Set(['import NitroModules']);
  for (const line of twinCode.split('\n')) {
    if (/^import\s+\w+/.test(line) && !line.includes('NitroModules'))
      imports.add(line.trim());
  }
  write(
    `packages/${pkgName}/ios/Hybrid${pascalName}Module.swift`,
    `// @generated by scripts/gen-nitro-packages.mjs. Do not edit by hand.
${[...imports].join('\n')}

${twinCode.trim()}

${SWIFT_HELPERS}
// @NITRO-HYBRID-START
final class Hybrid${pascalName}Module: Hybrid${pascalName}ModuleSpec {
  private let twin = _Twin${twinClass}()
// @NITRO-HYBRID-METHODS
}
`,
  );
  return { dir, pkgName, pascalName, methods, twinClass, twinFuncs };
}

// ---------- phase 2: fill hybrids from generated nitrogen specs ----------
import { execFileSync } from 'node:child_process';

function splitTopLevel(raw) {
  const parts = [];
  let depth = 0;
  let cur = '';
  for (const ch of raw) {
    if (ch === '<' || ch === '[' || ch === '(') depth++;
    if (ch === '>' || ch === ']' || ch === ')') depth--;
    if (ch === ',' && depth === 0) {
      parts.push(cur);
      cur = '';
    } else cur += ch;
  }
  if (cur.trim()) parts.push(cur);
  return parts;
}

function parseSwiftSpec(text) {
  const funcs = [];
  const re = /func\s+(\w+)\s*\(([^)]*)\)\s*throws(?:\s*->\s*([^\n{]+))?/g;
  let m;
  while ((m = re.exec(text))) {
    if (m[1] === 'toString' || m[1] === 'getCxxWrapper') continue;
    funcs.push({
      name: m[1],
      paramsRaw: m[2].trim(),
      ret: (m[3] ?? 'Void').trim(),
    });
  }
  return funcs;
}

function parseSwiftVariantCases(pkgDir, variantType) {
  const file = path.join(
    pkgDir,
    `nitrogen/generated/ios/swift/${variantType}.swift`,
  );
  if (!fs.existsSync(file)) return [];
  const cases = [];
  for (const line of fs.readFileSync(file, 'utf8').split('\n')) {
    const m = line.match(/^\s*case\s+(\w+)\(([^)]+)\)/);
    if (m) cases.push({ name: m[1], type: m[2].trim() });
  }
  return cases;
}

function swiftScalarCase(cases, swiftType) {
  const found = cases.find((c) => c.type === swiftType);
  return found ? found.name : null;
}

function swiftConvert(tsType, expr, swiftRet, pkgDir) {
  // returns {pre: string[], expr} converting Any-ish expr to nitro swift type
  const variantMatch = swiftRet.match(/Variant_[\w]+/);
  const cases = variantMatch
    ? parseSwiftVariantCases(pkgDir, variantMatch[0])
    : [];
  const wrap = (valExpr, swiftType) => {
    const c = swiftScalarCase(cases, swiftType);
    return c ? `.${c}(${valExpr})` : valExpr;
  };
  const wrapNull = () => {
    const c = swiftScalarCase(cases, 'NullType');
    return c ? `.${c}(NullType.null)` : 'NullType.null';
  };
  switch (tsType) {
    case 'boolean':
      return { pre: [], expr: `_nitroBool(${expr})` };
    case 'number':
      return { pre: [], expr: `_nitroDouble(${expr})` };
    case 'string':
      return { pre: [], expr: `_nitroString(${expr})` };
    case 'string[]':
      return { pre: [], expr: `_nitroStringArray(${expr})` };
    case 'number[]':
      return { pre: [], expr: `_nitroDoubleArray(${expr})` };
    case 'Record<string, string | number | boolean | null>': {
      const pre = [
        `var __out: ${swiftRet} = [:]`,
        `for (k, v) in _nitroMap(${expr}) {`,
        `  if v is NSNull { __out[k] = ${wrapNull()} } else if let b = v as? Bool { __out[k] = ${wrap('b', 'Bool')} } else if let s = v as? String { __out[k] = ${wrap('s', 'String')} } else { __out[k] = ${wrap('_nitroDouble(v)', 'Double')} }`,
        `}`,
      ];
      return { pre, expr: '__out' };
    }
    case 'Record<string, string | number | boolean | null>[]': {
      const pre = [
        `let __arr: ${swiftRet} = _nitroMapArray(${expr}).map { __m in`,
        `  var __out: ${swiftRet.startsWith('[') ? swiftRet.slice(1, -1) : swiftRet} = [:]`,
        `  for (k, v) in __m {`,
        `    if v is NSNull { __out[k] = ${wrapNull()} } else if let b = v as? Bool { __out[k] = ${wrap('b', 'Bool')} } else if let s = v as? String { __out[k] = ${wrap('s', 'String')} } else { __out[k] = ${wrap('_nitroDouble(v)', 'Double')} }`,
        `  }`,
        `  return __out`,
        `}`,
      ];
      return { pre, expr: '__arr' };
    }
    default: {
      if (tsType.endsWith('| null')) {
        const inner = tsType.replace(/\s*\|\s*null$/, '').trim();
        const nonNull = cases.find((c) => c.type !== 'NullType');
        const nullCase = swiftScalarCase(cases, 'NullType');
        if (nonNull) {
          const innerConv = swiftConvert(inner, expr, nonNull.type, pkgDir);
          return {
            pre: innerConv.pre,
            expr: `(_nitroIsNull(${expr}) ? .${nullCase}(NullType.null) : .${nonNull.name}(${innerConv.expr}))`,
          };
        }
      }
      return { pre: [], expr };
    }
  }
}

function swiftParamConvert(twinType, nitroSwiftType, expr) {
  if (!twinType || twinType === nitroSwiftType) return expr;
  if (twinType === 'Any') return expr;
  if (twinType === 'Int' && nitroSwiftType === 'Double') return `Int(${expr})`;
  if (twinType === 'Float' && nitroSwiftType === 'Double')
    return `Float(${expr})`;
  if (
    twinType === 'Double' &&
    (nitroSwiftType === 'Int' || nitroSwiftType === 'Float')
  )
    return `Double(${expr})`;
  if (twinType === 'String') return `String(describing: ${expr})`;
  return expr;
}

function fillSwiftHybrid(info) {
  const pkgDir = path.join(root, `packages/${info.pkgName}`);
  const specText = fs.readFileSync(
    path.join(
      pkgDir,
      `nitrogen/generated/ios/swift/Hybrid${info.pascalName}ModuleSpec.swift`,
    ),
    'utf8',
  );
  const specFuncs = parseSwiftSpec(specText);
  const byName = new Map(info.methods.map((m) => [m.name, m]));
  const bodies = [];
  for (const sf of specFuncs) {
    const ts = byName.get(sf.name);
    if (!ts)
      throw new Error(
        `${info.dir}: generated spec method ${sf.name} not in nitro.ts`,
      );
    const twinFn = info.twinFuncs.get(sf.name);
    // nitro params from generated spec: "label name: Type, ..."
    const nitroParams = sf.paramsRaw
      ? splitTopLevel(sf.paramsRaw).map((p) => {
          const idx = p.indexOf(':');
          const name = p.slice(0, idx).trim();
          return { label: name, name, type: p.slice(idx + 1).trim() };
        })
      : [];
    const callArgs = nitroParams
      .map((np, i) => {
        const tp = twinFn?.params[i];
        const label = tp ? tp.label : np.label;
        const converted = swiftParamConvert(tp?.type, np.type, np.name);
        return label === '_' ? `${converted}` : `${label}: ${converted}`;
      })
      .join(', ');
    const call = `twin.${twinFn?.swiftName ?? sf.name}(${callArgs})`;
    const { promise, type } = baseType(ts.ret);
    const sigParams = sf.paramsRaw;
    const sig = `  func ${sf.name}(${sigParams}) throws -> ${sf.ret} {`;
    if (type === 'void' && !promise) {
      bodies.push(`${sig}\n    _ = ${call}\n  }`);
    } else if (type === 'void' && promise) {
      bodies.push(
        `${sig}\n    _ = ${call}\n    return Promise.resolved(withResult: ())\n  }`,
      );
    } else {
      const conv = swiftConvert(
        type,
        '__r',
        promise ? sf.ret.replace(/^Promise<(.+)>$/, '$1') : sf.ret,
        pkgDir,
      );
      const pre = conv.pre.map((l) => `    ${l}`).join('\n');
      const retExpr = promise
        ? `Promise.resolved(withResult: ${conv.expr})`
        : conv.expr;
      bodies.push(
        `${sig}\n    let __r = ${call}\n${pre ? pre + '\n' : ''}    return ${retExpr}\n  }`,
      );
    }
  }
  const hybridPath = path.join(
    pkgDir,
    `ios/Hybrid${info.pascalName}Module.swift`,
  );
  let code = fs.readFileSync(hybridPath, 'utf8');
  code = code.replace('// @NITRO-HYBRID-METHODS', bodies.join('\n'));
  fs.writeFileSync(hybridPath, code);
}

// ---------- Android ----------
function transplantAndroidFile(text, isKotlin) {
  let out = transplantAndroid(text, isKotlin);
  out = out.replace(/[\w.]+\.sendGlobalEvent\([\s\S]*?\);\s*/g, '');
  out = out.replace(/\bparams\.add\([^;]*;\s*/g, '');
  out = out.replace(/\blynxContext\.getContext\(\)/g, 'mContext');
  out = out.replaceAll(
    'com.lynx.react.bridge.WritableMap',
    'com.facebook.react.bridge.WritableMap',
  );
  out = out.replaceAll(
    'com.lynx.jsbridge.Arguments',
    'com.facebook.react.bridge.Arguments',
  );
  out = out.replaceAll(
    'com.lynx.react.bridge.WritableArray',
    'com.facebook.react.bridge.WritableArray',
  );
  out = out.replaceAll('@LynxMethod', '').replaceAll('@LynxNativeModule', '');
  if (isKotlin) {
    // class X(context: LynxContext) : XSpec(context) {  ->  class X(private val context: Context) {
    out = out.replace(
      /(class\s+\w+\s*\()([^)]*?)LynxContext(\s*:\s*\w+)?(\s*:\s*\w+\([^)]*\))?(?=\s*\{)/,
      (m, head, before, _ann, _sup, after) => {
        const params = before.trim();
        const nameMatch = params.match(/(\w+)\s*$/);
        const paramName = nameMatch ? nameMatch[1] : 'context';
        const prop =
          params && !params.includes('val ') && !params.includes('var ')
            ? `private val ${paramName}: android.content.Context`
            : before.replace(/LynxContext/g, 'android.content.Context');
        return `${head}${prop} ${after ?? ''}`;
      },
    );
    out = out.replace(/\bLynxContext\b/g, 'android.content.Context');
    // drop supertype clause remnants ": XSpec(...)" on class decl lines
    out = out.replace(/(:\s*)\w*Spec\([^)]*\)/g, '');
    out = out.replace(/:\s*\w+Spec\b/g, '');
    // add mContext alias after first class opening if twin uses mContext and no such member
    if (/\bmContext\b/.test(out) && !/val mContext|var mContext/.test(out)) {
      out = out.replace(
        /(\bclass\s+\w+[^{]*\{)/,
        '$1\n  private val mContext: android.content.Context\n    get() = context',
      );
    }
    out = out.replace(
      /class\s+(\w+)\s*\((\w+): android\.content\.Context\)/g,
      'class $1(private val $2: android.content.Context)',
    );
    out = out.replace(/\boverride\s+fun\b/g, 'fun');
    out = out.replace(
      /fun (onReceive|onSensorChanged|onAccuracyChanged|onChange)\(/g,
      'override fun $1(',
    );
    out = out.replace(/\boverride\s+val\b/g, 'val');
  } else {
    // Java
    out = out.replace(/\bLynxContext\b/g, 'android.content.Context');
    out = out.replace(
      /class\s+(\w+)\s+extends\s+\w+Spec(?:<[^>]+>)?/,
      'class $1',
    );
    out = out.replace(/super\s*\([^;]*\);/, (m) => {
      const inner = m.slice(m.indexOf('(') + 1, m.lastIndexOf(')')).trim();
      return inner ? `this.mContext = ${inner};` : '';
    });
    const cm = out.match(/class\s+(\w+)\s*\{/);
    if (cm && !out.includes('Context mContext')) {
      out = out.replace(
        cm[0],
        `${cm[0]}\n  private final android.content.Context mContext;`,
      );
    }
    out = out.replace(/@Override\s*/g, '');
  }
  return out;
}

function parseKotlinSpec(text) {
  const funcs = [];
  const re = /abstract fun\s+(\w+)\s*\(([^)]*)\)\s*(?::\s*([^\n{]+))?/g;
  let m;
  while ((m = re.exec(text))) {
    funcs.push({
      name: m[1],
      paramsRaw: m[2].trim(),
      ret: (m[3] ?? 'Unit').trim(),
    });
  }
  return funcs;
}

function parseTwinAndroidMethods(files) {
  const methods = new Map();
  for (const { code, isKotlin } of files) {
    if (isKotlin) {
      const re = /fun\s+(\w+)\s*\(([^)]*)\)/g;
      let m;
      while ((m = re.exec(code))) {
        const params = m[2].trim()
          ? m[2].split(',').map((p) => {
              const seg = p.trim().split(':');
              return {
                name: seg[0].trim().split(/\s+/).pop(),
                type: (seg[1] ?? '').trim(),
              };
            })
          : [];
        methods.set(m[1], params);
      }
    } else {
      const re = /public\s+[\w<>[\],?\s]+?\s+(\w+)\s*\(([^)]*)\)/g;
      let m;
      while ((m = re.exec(code))) {
        const params = m[2].trim()
          ? m[2].split(',').map((p) => {
              const seg = p.trim().split(/\s+/).filter(Boolean);
              return {
                name: seg[seg.length - 1],
                type: seg.slice(0, -1).join(' '),
              };
            })
          : [];
        methods.set(m[1], params);
      }
    }
  }
  return methods;
}

const KT_HELPERS = `
private fun nitroBool(v: Any?): Boolean = when (v) {
  is Boolean -> v
  is Number -> v.toDouble() != 0.0
  else -> false
}
private fun nitroDouble(v: Any?): Double = (v as? Number)?.toDouble() ?: 0.0
private fun nitroString(v: Any?): String = v?.toString() ?: ""
private fun nitroAnyMap(v: Any?): Map<String, Any?> = when (v) {
  is Map<*, *> -> v.entries.associate { it.key.toString() to it.value }
  else -> {
    // Bridge WritableMap (RN/Lynx) duck-typed via toHashMap().
    val converted = v?.javaClass?.getMethod("toHashMap")?.invoke(v) as? Map<*, *>
    converted?.entries?.associate { it.key.toString() to it.value } ?: emptyMap()
  }
}
private fun nitroStringList(v: Any?): List<String> = when (v) {
  is List<*> -> v.map { it?.toString() ?: "" }
  else -> {
    val converted = v?.javaClass?.getMethod("toArrayList")?.invoke(v) as? List<*>
    (converted ?: emptyList<Any?>()).map { it?.toString() ?: "" }
  }
}
private fun nitroDoubleList(v: Any?): List<Double> = when (v) {
  is List<*> -> v.map { (it as? Number)?.toDouble() ?: 0.0 }
  else -> emptyList()
}
`;

function variantTypeName(ktRet) {
  const m = (ktRet ?? '').match(/Variant_[\w]+/);
  return m ? m[0] : '';
}

function parseKtVariantCases(pkgDir, variantType) {
  if (!variantType) return [];
  const found = [];
  const walk = (d) => {
    for (const e of fs.readdirSync(d)) {
      const pth = path.join(d, e);
      if (fs.statSync(pth).isDirectory()) walk(pth);
      else if (e === `${variantType}.kt`) found.push(pth);
    }
  };
  walk(path.join(pkgDir, 'nitrogen/generated/android'));
  if (!found.length) return [];
  const text = fs.readFileSync(found[0], 'utf8');
  const cases = [];
  const re = /class\s+(\w+)\s*\((?:@\w+\s*)?val\s+\w+:\s*([^)]+)\)/g;
  let m;
  while ((m = re.exec(text)))
    cases.push({ caseName: m[1], typeName: m[2].trim() });
  return cases;
}

function ktConvert(tsType, expr, ktRet, pkgDir) {
  const variantType = variantTypeName(ktRet);
  const cases = parseKtVariantCases(pkgDir, variantType);
  const q = (caseName, val) => `${variantType}.${caseName}(${val})`;
  const caseFor = (typeName) => cases.find((c) => c.typeName === typeName);
  const scalarExpr = (v) => {
    const parts = [];
    const nullCase = caseFor('NullType');
    if (nullCase)
      parts.push(`null -> ${q(nullCase.caseName, 'NullType.NULL')}`);
    if (caseFor('Boolean'))
      parts.push(`is Boolean -> ${q(caseFor('Boolean').caseName, v)}`);
    if (caseFor('String'))
      parts.push(`is String -> ${q(caseFor('String').caseName, v)}`);
    if (caseFor('Double'))
      parts.push(
        `is Number -> ${q(caseFor('Double').caseName, `${v}.toDouble()`)}`,
      );
    if (caseFor('String'))
      parts.push(`else -> ${q(caseFor('String').caseName, `${v}.toString()`)}`);
    return `when (${v}) { ${parts.join('; ')} }`;
  };
  switch (tsType) {
    case 'boolean':
      return `nitroBool(${expr})`;
    case 'number':
      return `nitroDouble(${expr})`;
    case 'string':
      return `nitroString(${expr})`;
    case 'string[]':
      return (ktRet ?? '').startsWith('Array<')
        ? `nitroStringList(${expr}).toTypedArray()`
        : `nitroStringList(${expr})`;
    case 'number[]':
      return `nitroDoubleList(${expr})`;
    case 'Record<string, string | number | boolean | null>':
      return `nitroAnyMap(${expr}).mapValues { (_, v) -> ${scalarExpr('v')} }`;
    case 'Record<string, string | number | boolean | null>[]': {
      const mapped = `((${expr} as? List<*>) ?: emptyList<Any>()).map { nitroAnyMap(it).mapValues { (_, v) -> ${scalarExpr('v')} } }`;
      return (ktRet ?? '').startsWith('Array<')
        ? `${mapped}.toTypedArray()`
        : mapped;
    }
    default: {
      if (tsType.endsWith('| null')) {
        const inner = tsType.replace(/\s*\|\s*null$/, '').trim();
        const nullCase = caseFor('NullType');
        const valueCase = cases.find((c) => c.typeName !== 'NullType');
        if (nullCase && valueCase) {
          const innerConv = ktConvert(inner, expr, valueCase.typeName, pkgDir);
          return `if (${expr} == null) ${q(nullCase.caseName, 'NullType.NULL')} else ${q(valueCase.caseName, innerConv)}`;
        }
      }
      return expr;
    }
  }
}

function fillKotlinHybrid(info) {
  const pkgDir = path.join(root, `packages/${info.pkgName}`);
  const nitroJson = JSON.parse(read(`packages/${info.pkgName}/nitro.json`));
  const ktPkg = `com.margelo.nitro.${(nitroJson.android.androidNamespace ?? []).join('.')}`;
  const ktPkgPath = ktPkg.replaceAll('.', '/');
  const specFile = path.join(
    pkgDir,
    `nitrogen/generated/android/kotlin/${ktPkgPath}/Hybrid${info.pascalName}ModuleSpec.kt`,
  );
  const specFuncs = parseKotlinSpec(fs.readFileSync(specFile, 'utf8'));
  const byName = new Map(info.methods.map((m) => [m.name, m]));

  // transplant android twins
  const srcRoot = path.join(
    root,
    `packages/modules/${info.dir}/android/src/main/java`,
  );
  const twinFiles = [];
  {
    const stack = [srcRoot];
    while (stack.length) {
      const d = stack.pop();
      for (const e of fs.readdirSync(d)) {
        const p = path.join(d, e);
        if (fs.statSync(p).isDirectory()) {
          if (e !== 'generated') stack.push(p);
        } else if (e.endsWith('.java') || e.endsWith('.kt')) {
          twinFiles.push(p);
        }
      }
    }
  }
  twinFiles.sort();
  const transplanted = [];
  let twinClass = null;
  let twinFqn = null;
  for (const file of twinFiles) {
    const rel = path.relative(srcRoot, file);
    const isKotlin = file.endsWith('.kt');
    const code = transplantAndroidFile(fs.readFileSync(file, 'utf8'), isKotlin);
    const dest = `packages/${info.pkgName}/android/src/main/java/${rel}`;
    write(dest, code);
    transplanted.push({ code, isKotlin });
    const cm = code.match(/class\s+(\w+)/);
    if (cm && !twinClass) {
      twinClass = cm[1];
      const pkgLine = code.match(/^package\s+([\w.]+)/m);
      twinFqn = pkgLine ? `${pkgLine[1]}.${cm[1]}` : cm[1];
    }
  }
  if (!twinClass) throw new Error(`${info.dir}: no android twin class`);
  const unwrapUser = transplanted.find((t) =>
    t.code.includes('NitroContextUtils.unwrap'),
  );
  if (unwrapUser) {
    const pkgLine = unwrapUser.code.match(/^package\s+([\w.]+)/m);
    const helperPkg = pkgLine ? pkgLine[1] : 'com.strata';
    write(
      `packages/${info.pkgName}/android/src/main/java/${helperPkg.replaceAll('.', '/')}/NitroContextUtils.java`,
      `package ${helperPkg};\n\nimport android.app.Activity;\nimport android.content.Context;\nimport android.content.ContextWrapper;\n\n/** Unwraps a Lynx/RN context to its hosting Activity, if any. */\npublic final class NitroContextUtils {\n  private NitroContextUtils() {}\n\n  public static Activity unwrap(Context context) {\n    Context current = context;\n    while (current instanceof ContextWrapper && !(current instanceof Activity)) {\n      current = ((ContextWrapper) current).getBaseContext();\n    }\n    return current instanceof Activity ? (Activity) current : null;\n  }\n}\n`,
    );
  }
  const twinMethods = parseTwinAndroidMethods(transplanted);

  const bodies = [];
  for (const sf of specFuncs) {
    const ts = byName.get(sf.name);
    if (!ts)
      throw new Error(`${info.dir}: kt spec method ${sf.name} not in nitro.ts`);
    const twinParams = twinMethods.get(sf.name) ?? [];
    const nitroParams = sf.paramsRaw
      ? splitTopLevel(sf.paramsRaw).map((p) => {
          const idx = p.indexOf(':');
          return {
            name: p.slice(0, idx).trim(),
            type: p.slice(idx + 1).trim(),
          };
        })
      : [];
    const callArgs = nitroParams
      .map((np, i) => {
        const tp = twinParams[i]?.type ?? '';
        if (tp === 'Float' && np.type === 'Double')
          return `${np.name}.toFloat()`;
        if (tp === 'Int' && np.type === 'Double') return `${np.name}.toInt()`;
        if (tp === 'Long' && np.type === 'Double') return `${np.name}.toLong()`;
        return np.name;
      })
      .join(', ');
    const call = `twin.${sf.name}(${callArgs})`;
    const { promise, type } = baseType(ts.ret);
    const innerRet = promise ? sf.ret.replace(/^Promise<(.+)>$/, '$1') : sf.ret;
    if (type === 'void' && !promise) {
      bodies.push(
        `  override fun ${sf.name}(${sf.paramsRaw}): ${sf.ret} {\n    ${call}\n  }`,
      );
    } else if (type === 'void' && promise) {
      bodies.push(
        `  override fun ${sf.name}(${sf.paramsRaw}): ${sf.ret} {\n    ${call}\n    return Promise.resolved(Unit)\n  }`,
      );
    } else {
      const conv = ktConvert(type, '__r', innerRet, pkgDir);
      bodies.push(
        `  override fun ${sf.name}(${sf.paramsRaw}): ${sf.ret} {\n    val __r = ${call}\n    return ${promise ? `Promise.resolved(${conv})` : conv}\n  }`,
      );
    }
  }

  const hybridKt = `// @generated by scripts/gen-nitro-packages.mjs. Do not edit by hand.
package ${ktPkg}

import com.margelo.nitro.NitroModules
import com.margelo.nitro.core.NullType
import com.margelo.nitro.core.Promise
${twinFqn && twinFqn !== twinClass ? `import ${twinFqn}\n` : ''}
${KT_HELPERS}
class Hybrid${info.pascalName}Module : Hybrid${info.pascalName}ModuleSpec() {
  private val twin by lazy {
    ${twinClass}(NitroModules.applicationContext ?: throw IllegalStateException("Nitro application context unavailable"))
  }

${bodies.join('\n')}
}
`;
  write(
    `packages/${info.pkgName}/android/src/main/java/${ktPkgPath}/Hybrid${info.pascalName}Module.kt`,
    hybridKt,
  );

  // android package scaffolding from haptics template
  const libName = nitroJson.android.androidCxxLibName;
  const pkgSlug = libName.replace('strata_', '');
  const gradleTemplate = read(
    'packages/strata-nitro-haptics/android/build.gradle',
  );
  let gradle = gradleTemplate
    .replaceAll('strata_haptics', libName)
    .replaceAll('com.strata.haptics', `com.strata.${pkgSlug}`);
  if (!gradle.includes('yearclass')) {
    gradle = gradle.replace(
      'implementation project(":react-native-nitro-modules")',
      'implementation project(":react-native-nitro-modules")\n  implementation "androidx.annotation:annotation:1.11.0"\n  implementation "androidx.core:core:1.19.1"\n  implementation "androidx.appcompat:appcompat:1.8.0"\n  implementation "com.facebook.device.yearclass:yearclass:2.1.0"',
    );
  }
  write(`packages/${info.pkgName}/android/build.gradle`, gradle);
  const cmakeTemplate = read(
    'packages/strata-nitro-haptics/android/CMakeLists.txt',
  );
  write(
    `packages/${info.pkgName}/android/CMakeLists.txt`,
    cmakeTemplate.replaceAll('strata_haptics', libName),
  );
  write(
    `packages/${info.pkgName}/android/metadata.cpp`,
    `// @generated by scripts/gen-nitro-packages.mjs. Do not edit by hand.\nnamespace ${libName} { void metadata() {} }\n`,
  );
  write(
    `packages/${info.pkgName}/android/src/main/cpp/cpp-adapter.cpp`,
    `// @generated by scripts/gen-nitro-packages.mjs. Do not edit by hand.\n#include <jni.h>\n#include <fbjni/fbjni.h>\n#include "${libName}OnLoad.hpp"\n\nJNIEXPORT jint JNICALL JNI_OnLoad(JavaVM* vm, void*) {\n  return facebook::jni::initialize(vm, []() {\n    margelo::nitro::strata::${pkgSlug}::registerAllNatives();\n  });\n}\n`,
  );
  write(
    `packages/${info.pkgName}/android/src/main/AndroidManifest.xml`,
    '<manifest xmlns:android="http://schemas.android.com/apk/res/android">\n</manifest>\n',
  );
  write(
    `packages/${info.pkgName}/android/src/main/java/com/strata/${pkgSlug}/Strata${info.pascalName}Package.kt`,
    `// @generated by scripts/gen-nitro-packages.mjs. Do not edit by hand.\npackage com.strata.${pkgSlug}\n\nimport com.facebook.react.ReactPackage\nimport com.facebook.react.bridge.NativeModule\nimport com.facebook.react.bridge.ReactApplicationContext\nimport com.facebook.react.uimanager.ViewManager\n\nclass Strata${info.pascalName}Package : ReactPackage {\n  init {\n    System.loadLibrary("${libName}")\n  }\n\n  override fun createNativeModules(reactContext: ReactApplicationContext): List<NativeModule> =\n    emptyList()\n\n  override fun createViewManagers(reactContext: ReactApplicationContext): List<ViewManager<*, *>> =\n    emptyList()\n}\n`,
  );
}

const dirs = fs
  .readdirSync(path.join(root, 'packages/modules'))
  .filter((d) => fs.existsSync(path.join(root, `packages/modules/${d}/nitro`)))
  .sort()
  .filter((d) => !filter || d === filter);

let generated = [];
for (const dir of dirs) {
  if (EXISTING.has(dir)) continue;
  const info = generateModule(dir);
  if (info) generated.push(info);
  console.log('scaffolded', dir);
}

if (!skipNitrogen) {
  for (const info of generated) {
    const pkgDir = path.join(root, `packages/${info.pkgName}`);
    const nitrogenBin = path.join(pkgDir, 'node_modules/.bin/nitrogen');
    if (!fs.existsSync(nitrogenBin)) {
      throw new Error(
        `${info.pkgName}: nitrogen missing — run pnpm install first`,
      );
    }
    execFileSync(nitrogenBin, [], { cwd: pkgDir, stdio: 'inherit' });
    console.log('nitrogen ok', info.dir);
  }
}

for (const info of generated) {
  fillSwiftHybrid(info);
  fillKotlinHybrid(info);
  console.log('hybrids filled', info.dir);
}

// ---------- showcase App.tsx ----------
function probeFor(methods) {
  const pick =
    methods.find(
      (m) =>
        m.params.length === 0 &&
        !m.ret.startsWith('void') &&
        !m.ret.startsWith('Promise<void>'),
    ) ?? methods.find((m) => m.params.length === 0);
  return pick ? pick.name : null;
}
{
  const allDirs = fs
    .readdirSync(path.join(root, 'packages/modules'))
    .filter((d) =>
      fs.existsSync(path.join(root, `packages/modules/${d}/nitro`)),
    )
    .sort();
  const probeOf = (d) => {
    const pascalName = pascal(d);
    return probeFor(
      parseNitroSpec(
        read(`packages/modules/${d}/nitro/${pascalName}Module.nitro.ts`),
      ),
    );
  };
  const imports = allDirs
    .filter((d) => !EXISTING.has(d) && probeOf(d))
    .map((d) => `import { ${camel(d)} } from '@lynxpo/strata-nitro-${d}';`)
    .join('\n');
  const entries = allDirs
    .map((d) => {
      const pascalName = pascal(d);
      const methods = parseNitroSpec(
        read(`packages/modules/${d}/nitro/${pascalName}Module.nitro.ts`),
      );
      const probe = probeFor(methods);
      const expr = probe ? `${camel(d)}.${probe}()` : 'undefined';
      return `    { name: '${d}', probe: () => ${expr} },`;
    })
    .join('\n');
  write(
    'apps/nitro-host/App.tsx',
    `// @generated by scripts/gen-nitro-packages.mjs. Do not edit by hand.
import { haptics } from '@lynxpo/strata-nitro-haptics';
import { secureStore } from '@lynxpo/strata-nitro-secure-store';
${imports}
import { useEffect, useState } from 'react';
import { Pressable, ScrollView, StyleSheet, Text, View } from 'react-native';

const MODULES: { name: string; probe: () => unknown }[] = [
${entries}
];

function formatResult(value: unknown): string {
  if (value === undefined) return 'registered (no probe)';
  try {
    const text = JSON.stringify(value) ?? String(value);
    return text.length > 90 ? text.slice(0, 90) + '…' : text;
  } catch {
    return String(value);
  }
}

export default function App() {
  const [boot, setBoot] = useState('idle');
  const [results, setResults] = useState<Record<string, string>>({});

  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const supported = await haptics.supportsHaptics();
        haptics.impact('medium');
        haptics.notification('success');
        haptics.selection();
        await secureStore.setItem('spike', 'ok');
        const value = await secureStore.getItem('spike');
        await secureStore.deleteItem('spike');
        if (!cancelled) setBoot('boot: ' + String(supported && value === 'ok'));
      } catch (error) {
        if (!cancelled) setBoot('boot error: ' + String(error));
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  const runProbe = async (name: string, probe: () => unknown) => {
    try {
      const value = await probe();
      setResults((prev) => ({ ...prev, [name]: formatResult(value) }));
    } catch (error) {
      setResults((prev) => ({ ...prev, [name]: 'error: ' + String(error) }));
    }
  };

  return (
    <ScrollView contentContainerStyle={styles.container}>
      <Text style={styles.title}>Strata Nitro host</Text>
      <Text style={styles.status}>{boot}</Text>
      <Text style={styles.subtitle}>{MODULES.length} Nitro modules registered</Text>
      {MODULES.map((mod) => (
        <View key={mod.name} style={styles.row}>
          <Text style={styles.name}>{mod.name}</Text>
          <Text style={styles.result}>{results[mod.name] ?? '—'}</Text>
          <Pressable onPress={() => runProbe(mod.name, mod.probe)} style={styles.button}>
            <Text style={styles.buttonText}>Probe</Text>
          </Pressable>
        </View>
      ))}
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  container: { alignItems: 'stretch', padding: 20, gap: 10 },
  title: { fontSize: 22, fontWeight: '700', textAlign: 'center' },
  subtitle: { fontSize: 14, textAlign: 'center', color: '#666' },
  status: { fontFamily: 'Menlo', fontSize: 12, textAlign: 'center' },
  row: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
    borderWidth: 1,
    borderColor: '#ddd',
    borderRadius: 10,
    padding: 10,
  },
  name: { fontSize: 15, fontWeight: '600', width: 150 },
  result: { flex: 1, fontSize: 12, fontFamily: 'Menlo' },
  button: {
    backgroundColor: '#0af',
    borderRadius: 8,
    paddingHorizontal: 12,
    paddingVertical: 6,
  },
  buttonText: { color: '#fff', fontSize: 13, fontWeight: '600' },
});
`,
  );
  console.log('showcase App.tsx written:', allDirs.length, 'modules');
}

console.log('total:', generated.length);
// Format generated JS/TS/JSON with the repo oxfmt config so a
// regen stays format-clean.
try {
  const oxfmt = path.join(root, 'node_modules/.bin/oxfmt');
  if (fs.existsSync(oxfmt)) {
    const targets = generated
      .map((g) => `packages/${g.pkgName}`)
      .concat('apps/nitro-host/App.tsx');
    execFileSync(oxfmt, targets, { cwd: root, stdio: 'inherit' });
  }
} catch {
  // oxfmt unavailable (fresh clone before install) —format later via pnpm format.
}
