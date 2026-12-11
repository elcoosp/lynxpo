import { defineConfig } from '@rslib/core';

export default defineConfig({
  lib: [
    {
      format: 'esm' as const,
      syntax: 'es2021' as const,
      dts: true,
      bundle: false,
      source: {
        entry: {
          index: './src/index.ts',
        },
      },
      output: {
        distPath: {
          root: './dist',
        },
        filename: {
          js: 'index.js',
        },
      },
    },
    {
      format: 'cjs' as const,
      syntax: 'es2021' as const,
      dts: false,
      bundle: false,
      source: {
        entry: {
          index: './src/index.ts',
        },
      },
      output: {
        distPath: {
          root: './dist/cjs',
        },
        filename: {
          js: 'index.cjs',
        },
      },
    },
  ],
});
