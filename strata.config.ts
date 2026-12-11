/**
 * Strata project configuration (M5).
 *
 * This TypeScript file is the human-facing config layer: a valibot
 * schema plus the repo's own values. `scripts/gen-config.mjs`
 * validates it and compiles it down to `strata.config.json`, the
 * machine layer consumed by the Rust `strata-prebuild` crate.
 * `pnpm check:config` fails on drift between the two.
 */
import * as v from 'valibot';

export const StrataConfigSchema = v.object({
  ios: v.optional(v.boolean(), true),
  android: v.optional(v.boolean(), true),
});

export type StrataConfig = v.InferOutput<typeof StrataConfigSchema>;

export const config: StrataConfig = {
  ios: true,
  android: true,
};
