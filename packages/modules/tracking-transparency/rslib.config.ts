import { defineConfig } from '@rslib/core';

const engine = (entry: string, root: string) => ({
  format: 'esm' as const,
  syntax: 'es2021' as const,
  dts: true,
  bundle: false,
  source: {
    entry: {
      index: entry,
    },
  },
  output: {
    distPath: {
      root,
    },
    filename: {
      js: 'index.js',
    },
  },
});

export default defineConfig({
  lib: [
    engine('./facade/lynx.ts', './dist/lynx'),
    engine('./facade/nitro.ts', './dist/nitro'),
    engine('./react/tracking-transparency.ts', './dist/react'),
  ],
});
