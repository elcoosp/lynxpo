/**
 * @module view-symbols
 * @platforms android,ios
 * @class C
 * @view StrataSymbolsView
 *
 * Class-C shared view skeleton for the legacy `<lynxpo-symbols>` host
 * view (props: name, weight, scale, symbol-type, tint-color,
 * point-size).
 */
export interface SymbolsViewSpec {
  name: string;
  weight: string;
  scale: string;
  symbolType: string;
  tintColor: string;
  pointSize: number;
}
