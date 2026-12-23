/**
 * @module view-video
 * @platforms android,ios
 * @class C
 * @view StrataVideoView
 *
 * Class-C shared view skeleton for the legacy `<strata-video>` host
 * view (props: source, muted, loop).
 */
export interface VideoViewSpec {
  source: string;
  muted: boolean;
  loop: boolean;
}
