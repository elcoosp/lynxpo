/**
 * @module view-linear-gradient
 * @platforms android,ios
 * @class C
 * @view StrataLinearGradientView
 *
 * Class-C shared view skeleton for the legacy `<linear-gradient>` host
 * view (LynxpoLinearGradient.m props: colors, locations, start, end;
 * start/end are `{x, y}` point records).
 */
export interface LinearGradientViewSpec {
  colors: string[];
  locations: number[];
  start: Record<string, unknown>;
  end: Record<string, unknown>;
}
