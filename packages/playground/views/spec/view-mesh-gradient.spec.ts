/**
 * @module view-mesh-gradient
 * @platforms android,ios
 * @class C
 * @view StrataMeshGradientView
 *
 * Class-C shared view skeleton for the legacy `<lynxpo-mesh-gradient>`
 * host view (props: colors, points, columns, rows, smooths-colors).
 * `points` carries the flattened mesh geometry coordinates.
 */
export interface MeshGradientViewSpec {
  colors: string[];
  points: number[];
  columns: number;
  rows: number;
  smoothsColors: boolean;
}
