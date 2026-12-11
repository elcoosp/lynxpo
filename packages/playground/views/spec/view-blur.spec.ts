/**
 * @module view-blur
 * @platforms android,ios
 * @class C
 * @view StrataBlurView
 *
 * Class-C shared view skeleton for the legacy `<lynxpo-blur>` host view
 * (LynxpoBlurView.m props: tint, intensity, border-radius). Hyphenated
 * legacy prop names map to camelCase identifiers here; the generated
 * registration carries the camelCase keys (Lynx-side kebab aliasing is
 * an integration-time concern, documented in migration/views/PORT.md).
 */
export interface BlurViewSpec {
  tint: string;
  intensity: number;
  borderRadius: number;
}
