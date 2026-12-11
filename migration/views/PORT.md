# host views W3/W4 port brief (Class C)

## Legacy surface

The 13 host views live in `packages/playground/src/host/LynxpoHost/`
(ObjC `LynxUI` subclasses + inner `UIView`s), registered via
`LYNX_LAZY_REGISTER_UI` with `LYNX_PROP_SETTER` prop macros:

| Legacy tag             | Module (`view-*`)      | Element                    | Props (legacy → spec camelCase)                       |
| ---------------------- | ---------------------- | -------------------------- | ----------------------------------------------------- |
| `lynxpo-blur`          | `view-blur`            | `StrataBlurView`           | tint, intensity, borderRadius                         |
| `lynxpo-camera`        | `view-camera`          | `StrataCameraView`         | active, facing                                        |
| `lynxpo-checkbox`      | `view-checkbox`        | `StrataCheckboxView`       | checked, color, style, disabled                       |
| `lynxpo-dom`           | `view-dom`             | `StrataDomView`            | markup, source                                        |
| `lynxpo-gl`            | `view-gl`              | `StrataGlView`             | clearColor                                            |
| `lynxpo-glass-effect`  | `view-glass-effect`    | `StrataGlassEffectView`    | borderRadius, tintColor, style, interactive           |
| `lynxpo-image`         | `view-image`           | `StrataImageView`          | source, tintColor, contentFit                         |
| `linear-gradient`      | `view-linear-gradient` | `StrataLinearGradientView` | colors, locations, start, end                         |
| `lynxpo-mesh-gradient` | `view-mesh-gradient`   | `StrataMeshGradientView`   | colors, points, columns, rows, smoothsColors          |
| `lynxpo-symbols`       | `view-symbols`         | `StrataSymbolsView`        | name, weight, scale, symbolType, tintColor, pointSize |
| `lynxpo-ui-button`     | `view-ui-button`       | `StrataUIButtonView`       | title, color, disabled                                |
| `lynxpo-video`         | `view-video`           | `StrataVideoView`          | source, muted, loop                                   |
| `lynxpo-widget-card`   | `view-widget-card`     | `StrataWidgetCardView`     | cornerRadius, backgroundColor                         |

Prop types come from the `LYNX_PROP_SETTER` signatures (`NSString*` →
string, `NSNumber*`/`CGFloat`/`NSInteger` → number, `BOOL` → boolean,
`NSArray<NSString*>*` → string[], `NSArray<NSNumber*>*` → number[],
`NSDictionary*` → Record). Hyphenated legacy prop names map to
camelCase identifiers (spec property names must be static identifiers);
the generated registration carries camelCase keys — Lynx-side kebab
aliasing lands with native integration.

## Target

- Specs: `packages/playground/views/spec/view-*.spec.ts` (`@class C`,
  `@view <Element>`), discovered by `strata-codegen generate --all`
  like module specs. Generated per-view artifacts (Swift/Kotlin
  subclass skeletons + `registration.json` dual-engine map, plus the
  standard facade/nitro/types set; contract suites are skipped for
  Class-C specs by the generator (0 methods = empty suite), which
  `check:codegen` golden comparison covers instead) live in
  `packages/playground/views/<module>/` and golden fixtures.
- Rendering templates now port the ObjC logic for all 13 views
  (generator templates keyed by element name, like the
  haptics/secure-store glue): Swift classes carry real rendering
  (gradient layers, CoreImage blur, visual-effect glass, WKWebView,
  Metal GL present loop with background fallback, layer-contents
  image resolution, mesh-gradient fallback layer, SF Symbol
  configuration, custom-drawn checkbox, AVPlayer/AVCaptureSession
  surfaces, styled card/button); Kotlin counterparts compile against
  android.jar (GradientDrawable/WebView/VideoView/custom-draw where
  the platform API allows; camera/gl/symbols are documented minimal
  surfaces pending Camera2/GL integration). Known divergences:
  blur synthesizes its source image instead of the host's embedded
  base64 photo; image remote loads stay synchronous like the ObjC
  original; Record-typed gradient points are stored as CGPoint in
  Swift templates. Props colliding with `UIView` owners
  (`tintColor`, `backgroundColor`) skeletonize suffixed
  (`tintColorValue`/`backgroundColorValue`) per the generator's
  collision map (unit-tested); registration keys keep spec names.
  All 13 Swift files pass `swiftc -typecheck`; all Kotlin files
  compile. Screenshot parity + Strata Go dual registration remain
  the M4/M7 integration steps; host ObjC views remain the live path.
- Host ObjC views remain the live rendering path until integration;
  nothing in the playground bundle changes in this wave.

## Acceptance

- `strata-codegen generate --all --check` covers all 13 view specs
  (79 golden modules total) byte-idempotently.
- Local gates: cargo fmt/clippy/test; pnpm build/typecheck/test/check:codegen/
  check:types/check:glue/biome.
