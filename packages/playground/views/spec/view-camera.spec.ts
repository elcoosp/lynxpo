/**
 * @module view-camera
 * @platforms android,ios
 * @class C
 * @view StrataCameraView
 *
 * Class-C shared view skeleton for the legacy `<strata-camera>` host
 * view (StrataCamera.m props: active, facing).
 */
export interface CameraViewSpec {
  active: boolean;
  facing: string;
}
