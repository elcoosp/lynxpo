# Test map

Baseline: **843** tests at commit `fd03327` (pre-Strata scoreboard).
Current: **1364** tests across 116 files (`pnpm test`, 2026-12-10).
Deleted tests: **none**.

The count may only move up. Every removed or replaced legacy test needs a row
here before the wave PR lands.

## M3 W1 — package cutover

| Legacy coverage                                                           | Strata replacement                                                                                                          | Disposition                           |
| ------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- | ------------------------------------- |
| `packages/modules/device/test/index.test.ts` legacy facade accessors      | Same file, rewritten against `facade/lynx` with a hoisted `NativeModules.DeviceModule` mock                                 | Replaced in place                     |
| W1 module facade/accessor behaviour                                       | `packages/modules/<module>/contract/<module>.contract.test.ts` for all 15 W1 modules                                        | Replaced by generated contract suites |
| Codegen fixture contracts                                                 | `crates/strata-codegen/tests/golden/<module>/contract/<module>.contract.test.ts` (17 fixtures: W1 + haptics + secure-store) | Kept additive                         |
| `packages/playground/test/module-facades.test.ts` legacy autolink loading | Same file, now loads dual-engine packages through `facade/lynx.ts`                                                          | Rewritten                             |
| `packages/playground/test/publish-readiness.test.ts` `@lynxpo/mods-*` set | Same file, now requires the 15 `@strata/*` dual-engine packages and their `exports` conditions                              | Rewritten                             |
| `packages/playground/test/mods-registry.test.ts`                          | Unchanged; registry still resolves every playground mod entry                                                               | Kept                                  |
| Permission-data tests (`permissions-data`, `android-perms-*`)             | Unchanged; `docs/permissions/` data is frozen                                                                               | Kept                                  |

W1 test changes are additive or in-place; no legacy test was deleted.

## M3 W2 — secure-store dual-engine cutover

| Legacy coverage                                                              | Strata replacement                                                                                                                                        | Disposition         |
| ---------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/secure-store` legacy `src/index.ts` facade (sandboxed API) | `packages/modules/secure-store/facade/lynx.ts` + `facade/nitro.ts` (`isAvailable`, `setItemAsync`, `getItemAsync`, `deleteItemAsync`, `isAvailableAsync`) | Replaced in place   |
| Legacy secure-store autolink fixture (`src/generated/SecureStoreModule.ts`)  | Regenerated autolink fixture plus generated `contract/secure-store.contract.test.ts` (dual-engine parity)                                                 | Replaced + additive |
| Playground `secureStoreInfo` direct native calls                             | Same hook imports `{ secureStore } from '@strata/secure-store'` and calls instance methods                                                                | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                          | Same file now includes `secure-store`                                                                                                                     | Extended            |

No secure-store test was removed; the package gained the generated contract suite
(6 tests).

## M3 W2 — sqlite portable core + dual-engine cutover

| Legacy coverage                                                | Strata replacement                                                                                                                  | Disposition         |
| -------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/sqlite` legacy `src/index.ts` accessor hooks | `packages/modules/sqlite/facade/lynx.ts` + `facade/nitro.ts` (`openDatabase`, `execSync`, `getAllSync`)                             | Replaced in place   |
| Legacy in-memory Android/iOS SQLite mirrors                    | `crates/strata-m-sqlite` portable core on pinned `rusqlite` 0.32.1, with memory/file round-trip and SQLite header page-format tests | Replaced by core    |
| Legacy secure-store/sqlite autolink fixture                    | Regenerated autolink fixture plus generated `contract/sqlite.contract.test.ts`                                                      | Replaced + additive |
| Playground `sqliteInfo` direct native calls                    | Same hook imports `{ sqlite } from '@strata/sqlite'` and runs CREATE + INSERT + SELECT                                              | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set            | Same file now includes `sqlite`                                                                                                     | Extended            |

No sqlite test was removed; the package gained the generated contract suite and
the Rust core tests, bringing the workspace to 998.

## M3 W2 — crypto portable core + dual-engine cutover

| Legacy coverage                                                | Strata replacement                                                                                                                                        | Disposition         |
| -------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/crypto` legacy `src/index.ts` accessor hooks | `packages/modules/crypto/facade/lynx.ts` + `facade/nitro.ts` (`getRandomBytes`, `randomUUID`, `getRandomBytesAsync`, `digestString`, `digestStringAsync`) | Replaced in place   |
| Legacy CommonCrypto/JCA digest+random twins                    | `crates/strata-m-crypto` portable core on RustCrypto (`sha1`/`sha2`/`md-5`), `base64`, `rand` OsRng, with known-answer-vector tests                       | Replaced by core    |
| Legacy crypto autolink fixture                                 | Regenerated autolink fixture plus generated `contract/crypto.contract.test.ts`                                                                            | Replaced + additive |
| Playground `cryptoInfo` direct native calls                    | Same hook imports `{ crypto } from '@strata/crypto'` and runs SHA-256/MD5/random/UUID rows                                                                | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set            | Same file now includes `crypto`                                                                                                                           | Extended            |

No crypto test was removed; the package gained the generated contract suite and
the Rust core tests.

## M3 W2 — contacts portable core + dual-engine cutover

| Legacy coverage                                                  | Strata replacement                                                                                                                         | Disposition         |
| ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ | ------------------- |
| `packages/modules/contacts` legacy `src/index.ts` accessor hooks | `packages/modules/contacts/facade/lynx.ts` + `facade/nitro.ts` (`permissionsAsync`, `requestPermission`, `contactCount`, `containerCount`) | Replaced in place   |
| Legacy CNContactStore/ContactsContract permission+count twins    | `crates/strata-m-contacts` portable core: permission-status normalization and gated, deduped record counting                               | Replaced by core    |
| Legacy contacts autolink fixture                                 | Regenerated autolink fixture plus generated `contract/contacts.contract.test.ts`                                                           | Replaced + additive |
| Playground `contactsInfo` direct native calls                    | Same hook imports `{ contacts } from '@strata/contacts'` and awaits `permissionsAsync()`                                                   | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set              | Same file now includes `contacts`                                                                                                          | Extended            |

No contacts test was removed; the package gained the generated contract suite and
the Rust core tests.

## M3 W2 — file-system portable core + dual-engine cutover

| Legacy coverage                                                     | Strata replacement                                                                                                                                                 | Disposition         |
| ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------- |
| `packages/modules/file-system` legacy `src/index.ts` accessor hooks | `packages/modules/file-system/facade/lynx.ts` + `facade/nitro.ts` (`writeAsStringAsync`, `readAsStringAsync`, `getInfoAsync`, `makeDirectoryAsync`, `deleteAsync`) | Replaced in place   |
| Legacy NSFileManager/java.io.File sandbox twins                     | `crates/strata-m-file-system` portable core (std::fs under a shim-supplied root), with sandbox/round-trip/info/delete tests                                        | Replaced by core    |
| Legacy file-system autolink fixture                                 | Regenerated autolink fixture plus generated `contract/file-system.contract.test.ts`                                                                                | Replaced + additive |
| Playground `fileSystemInfo` direct native calls                     | Same hook imports `{ fileSystem } from '@strata/file-system'` and runs write → read → info → delete                                                                | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                 | Same file now includes `file-system`                                                                                                                               | Extended            |

No file-system test was removed; the package gained the generated contract suite and
the Rust core tests.

## M3 W2 — image portable core + dual-engine cutover

| Legacy coverage                                               | Strata replacement                                                                                                                        | Disposition         |
| ------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/image` legacy `src/index.ts` accessor hooks | `packages/modules/image/facade/lynx.ts` + `facade/nitro.ts` (`getCacheSize`, `clearCache`, `prefetch`, `isImageLoading`, `cancelLoading`) | Replaced in place   |
| Legacy stub twins (no-op `0`/`false`)                         | `crates/strata-m-image` portable prefetch/cache state core, with lifecycle tests                                                          | Replaced by core    |
| Legacy image autolink fixture                                 | Regenerated autolink fixture plus generated `contract/image.contract.test.ts`                                                             | Replaced + additive |
| Playground `imageInfo` direct native calls                    | Same hook imports `{ image } from '@strata/image'` and reads cache/loading/prefetch rows                                                  | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set           | Same file now includes `image`                                                                                                            | Extended            |

No image test was removed; the package gained the generated contract suite and
the Rust core tests.

## M3 W2 — image-manipulator portable core + dual-engine cutover

| Legacy coverage                                                           | Strata replacement                                                                                                               | Disposition         |
| ------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/image-manipulator` legacy `src/index.ts` accessor hooks | `packages/modules/image-manipulator/facade/lynx.ts` + `facade/nitro.ts` (`manipulateAsync`, `isAvailableAsync`)                  | Replaced in place   |
| Legacy stub twins (iOS `NO`, Android stub map)                            | `crates/strata-m-image-manipulator` portable planning core: availability rules + actions/save-options parsing, with parser tests | Replaced by core    |
| Legacy image-manipulator autolink fixture                                 | Regenerated autolink fixture plus generated `contract/image-manipulator.contract.test.ts`                                        | Replaced + additive |
| Playground `imageManipulatorInfo` direct native calls                     | Same hook imports `{ imageManipulator } from '@strata/image-manipulator'` and awaits both calls                                  | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                       | Same file now includes `image-manipulator`                                                                                       | Extended            |

No image-manipulator test was removed; the package gained the generated contract suite and
the Rust core tests. The spec also corrects legacy surface drift: `manipulateAsync`
existed only in the Android twin + legacy facade (absent from legacy `types/` and iOS).

## M3 W2 — standard-web-crypto portable core + dual-engine cutover

| Legacy coverage                                                             | Strata replacement                                                                                                                       | Disposition         |
| --------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/standard-web-crypto` legacy `src/index.ts` accessor hooks | `packages/modules/standard-web-crypto/facade/lynx.ts` + `facade/nitro.ts` (`isAvailableAsync`, `randomBytesAsync`, `digestAsync`)        | Replaced in place   |
| Legacy CommonCrypto/JCA WebCrypto twins                                     | `crates/strata-m-standard-web-crypto` over the shared `strata-m-crypto` core: algorithm resolution, hex digests/randomness, parser tests | Replaced by core    |
| Legacy standard-web-crypto autolink fixture                                 | Regenerated autolink fixture plus generated `contract/standard-web-crypto.contract.test.ts`                                              | Replaced + additive |

No standard-web-crypto test was removed; the package gained the generated contract suite and
the Rust core tests. Playground `standard-web-cryptoInfo` now imports
`{ standardWebCrypto } from '@strata/standard-web-crypto'` (Rewritten), and
`publish-readiness.test.ts` includes `standard-web-crypto` (Extended).

## M3 W2 — blob portable core + dual-engine cutover

| Legacy coverage                                                                          | Strata replacement                                                                                                             | Disposition         |
| ---------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ | ------------------- |
| `packages/modules/blob` legacy `src/index.ts` (accessors + hand-written JS `Blob` class) | `packages/modules/blob/facade/lynx.ts` + `facade/nitro.ts` (`create`, `size`, `type`, `slice`, `bytes`, `text`, `arrayBuffer`) | Replaced in place   |
| Legacy NSMutableDictionary/ConcurrentHashMap blob twins                                  | `crates/strata-m-blob` portable store (base64 0.22 + shared UUID v4 ids), with clamping/round-trip tests                       | Replaced by core    |
| Legacy blob autolink fixture                                                             | Regenerated autolink fixture plus generated `contract/blob.contract.test.ts`                                                   | Replaced + additive |
| Playground workspace dependency                                                          | `@lynxpo/mods-blob` → `@strata/blob` (no playground showcase hook exists for this module)                                      | Swapped             |
| `publish-readiness.test.ts` dual-engine package set                                      | Same file now includes `blob`                                                                                                  | Extended            |

No blob test was removed; the package gained the generated contract suite and
the Rust core tests.

## M3 W2 — calendar portable core + dual-engine cutover

| Legacy coverage                                                  | Strata replacement                                                                                                                                  | Disposition         |
| ---------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/calendar` legacy `src/index.ts` accessor hooks | `packages/modules/calendar/facade/lynx.ts` + `facade/nitro.ts` (`getCalendars`, `getEvents`, `requestPermissions`, `getPermissions`, `createEvent`) | Replaced in place   |
| Legacy EventKit/Android calendar twins (mostly stubs)            | `crates/strata-m-calendar` portable core over shared `strata-m-contacts` permission snapshot: record parsing, ISO range filter, draft validation    | Replaced by core    |
| Legacy calendar autolink fixture                                 | Regenerated autolink fixture plus generated `contract/calendar.contract.test.ts`                                                                    | Replaced + additive |
| Playground `calendarInfo` direct native calls                    | Same hook imports `{ calendar } from '@strata/calendar'` and reads calendars/permissions, creates events                                            | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set              | Same file now includes `calendar`                                                                                                                   | Extended            |

No calendar test was removed; the package gained the generated contract suite and
the Rust core tests.

## M3 W2 — media-library portable core + dual-engine cutover

| Legacy coverage                                                       | Strata replacement                                                                                                                          | Disposition         |
| --------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/media-library` legacy `src/index.ts` accessor hooks | `packages/modules/media-library/facade/lynx.ts` + `facade/nitro.ts` (`permissionsAsync`, `requestPermission`, `albumsAsync`, `assetsAsync`) | Replaced in place   |
| Legacy Photos/MediaStore twins                                        | `crates/strata-m-media-library` over shared `strata-m-contacts`: PH authorization mapping, gated album grouping, pagination, tests          | Replaced by core    |
| Legacy media-library autolink fixture                                 | Regenerated autolink fixture plus generated `contract/media-library.contract.test.ts`                                                       | Replaced + additive |
| Playground `mediaLibraryInfo` direct native calls                     | Same hook imports `{ mediaLibrary } from '@strata/media-library'` and awaits the async reads                                                | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                   | Same file now includes `media-library`                                                                                                      | Extended            |

No media-library test was removed; the package gained the generated contract suite and
the Rust core tests.

## M3 W2 — music-library portable core + dual-engine cutover

| Legacy coverage                                                       | Strata replacement                                                                                                                    | Disposition         |
| --------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/music-library` legacy `src/index.ts` accessor hooks | `packages/modules/music-library/facade/lynx.ts` + `facade/nitro.ts` (`getAlbums`, `getSongs`, `requestPermissions`, `getPermissions`) | Replaced in place   |
| Legacy stub twins (iOS empty, Android demo tracks)                    | `crates/strata-m-music-library` over shared `strata-m-contacts`: record parsing, per-album filtering, duration totals, tests          | Replaced by core    |
| Legacy music-library autolink fixture                                 | Regenerated autolink fixture plus generated `contract/music-library.contract.test.ts`                                                 | Replaced + additive |
| Playground `musicLibraryInfo` direct native calls                     | Same hook imports `{ musicLibrary } from '@strata/music-library'` and reads albums/songs/permissions                                  | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                   | Same file now includes `music-library`                                                                                                | Extended            |

No music-library test was removed; the package gained the generated contract suite and
the Rust core tests.

## M3 W2 — health portable core + dual-engine cutover

| Legacy coverage                                                | Strata replacement                                                                                                                                                    | Disposition         |
| -------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/health` legacy `src/index.ts` accessor hooks | `packages/modules/health/facade/lynx.ts` + `facade/nitro.ts` (`isAvailableAsync`, `permissionsAsync`, `requestPermissionsAsync`, `recordsAsync`, `writeRecordsAsync`) | Replaced in place   |
| Legacy HealthKit stub / Android hard-coded maps                | `crates/strata-m-health` over shared `strata-m-contacts`/`strata-m-calendar`: snapshots, request/query/record parsing + filtering, tests                              | Replaced by core    |
| Legacy health autolink fixture                                 | Regenerated autolink fixture plus generated `contract/health.contract.test.ts`                                                                                        | Replaced + additive |
| Playground `healthInfo` direct native calls                    | Same hook imports `{ health } from '@strata/health'` and awaits the async reads/actions                                                                               | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set            | Same file now includes `health`                                                                                                                                       | Extended            |

No health test was removed; the package gained the generated contract suite and
the Rust core tests.

## M3 W3 — camera dual-engine cutover (Class B pilot)

| Legacy coverage                                                | Strata replacement                                                                                                                        | Disposition         |
| -------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/camera` legacy `src/index.ts` accessor hooks | `packages/modules/camera/facade/lynx.ts` + `facade/nitro.ts` (11 methods; `@permission` annotations from frozen `docs/permissions/` data) | Replaced in place   |
| Legacy camera autolink fixture                                 | Regenerated autolink fixture plus generated `contract/camera.contract.test.ts`                                                            | Replaced + additive |
| Playground `cameraInfo` + `CameraPreview` direct native calls  | Both import `{ camera } from '@strata/camera'`; permission reads awaited, session controls stay sync                                      | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set            | Same file now includes `camera`                                                                                                           | Extended            |

No camera test was removed; the package gained the generated contract suite.

## M3 W3 — location dual-engine cutover (Class B)

| Legacy coverage                                                  | Strata replacement                                                                                                                                                                                | Disposition         |
| ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/location` legacy `src/index.ts` accessor hooks | `packages/modules/location/facade/lynx.ts` + `facade/nitro.ts` (`providerStatus`, `permissionsAsync`, `requestPermission`, `currentPositionAsync`; `@permission` foreground-location annotations) | Replaced in place   |
| Legacy location autolink fixture                                 | Regenerated autolink fixture plus generated `contract/location.contract.test.ts`                                                                                                                  | Replaced + additive |
| Playground `locationInfo` direct native calls                    | Same hook imports `{ location } from '@strata/location'` and awaits permission/position reads                                                                                                     | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set              | Same file now includes `location`                                                                                                                                                                 | Extended            |

No location test was removed; the package gained the generated contract suite.

## M3 W3 — notifications dual-engine cutover (Class B)

| Legacy coverage                                                       | Strata replacement                                                                                                                                                                                                                                 | Disposition         |
| --------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/notifications` legacy `src/index.ts` accessor hooks | `packages/modules/notifications/facade/lynx.ts` + `facade/nitro.ts` (`permissionsAsync`, `requestPermission`, `isDeviceRegisteredForRemoteMessages`, `badgeCountAsync`, `devicePushTokenAsync`; Android-only `@permission` — iOS has no plist key) | Replaced in place   |
| Legacy notifications autolink fixture                                 | Regenerated autolink fixture plus generated `contract/notifications.contract.test.ts`                                                                                                                                                              | Replaced + additive |
| Playground `notificationsInfo` direct native calls                    | Same hook imports `{ notifications } from '@strata/notifications'` and awaits permission/badge/token reads                                                                                                                                         | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                   | Same file now includes `notifications`                                                                                                                                                                                                             | Extended            |

No notifications test was removed; the package gained the generated contract suite.

## M3 W3 — image-picker dual-engine cutover (Class B)

| Legacy coverage                                                      | Strata replacement                                                                                                                                                             | Disposition         |
| -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------- |
| `packages/modules/image-picker` legacy `src/index.ts` accessor hooks | `packages/modules/image-picker/facade/lynx.ts` + `facade/nitro.ts` (6 methods; callback `*Async(cb)` resolved to Promises, launches `@thread main`, `@permission` annotations) | Replaced in place   |
| Legacy image-picker autolink fixture                                 | Regenerated autolink fixture plus generated `contract/image-picker.contract.test.ts`                                                                                           | Replaced + additive |
| Playground `imagePickerInfo` direct native calls                     | Same hook imports `{ imagePicker } from '@strata/image-picker'` and awaits permission/launch reads                                                                             | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                  | Same file now includes `image-picker`                                                                                                                                          | Extended            |

No image-picker test was removed; the package gained the generated contract suite.

## M3 W3 — local-authentication dual-engine cutover (Class B)

| Legacy coverage                                                              | Strata replacement                                                                                                                                                            | Disposition         |
| ---------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/local-authentication` legacy `src/index.ts` accessor hooks | `packages/modules/local-authentication/facade/lynx.ts` + `facade/nitro.ts` (9 methods; callback `authenticateAsync` resolved to Promise, `@permission` biometrics annotation) | Replaced in place   |
| Legacy local-authentication autolink fixture                                 | Regenerated autolink fixture plus generated `contract/local-authentication.contract.test.ts`                                                                                  | Replaced + additive |
| Playground `localAuthenticationInfo` direct native calls                     | Same hook imports `{ localAuthentication } from '@strata/local-authentication'` and reads the sync getters                                                                    | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                          | Same file now includes `local-authentication`                                                                                                                                 | Extended            |

No local-authentication test was removed; the package gained the generated contract suite.

## M3 W3 — speech dual-engine cutover (Class B)

| Legacy coverage                                                | Strata replacement                                                                                 | Disposition         |
| -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/speech` legacy `src/index.ts` accessor hooks | `packages/modules/speech/facade/lynx.ts` + `facade/nitro.ts` (`isSpeaking`, `supported`, `voices`) | Replaced in place   |
| Legacy speech autolink fixture                                 | Regenerated autolink fixture plus generated `contract/speech.contract.test.ts`                     | Replaced + additive |
| Playground `speechInfo` direct native calls                    | Same hook imports `{ speech } from '@strata/speech'` and reads status/voices                       | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set            | Same file now includes `speech`                                                                    | Extended            |

No speech test was removed; the package gained the generated contract suite.

## M3 W3 — sensors dual-engine cutover (Class B)

| Legacy coverage                                                 | Strata replacement                                                                                                    | Disposition         |
| --------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/sensors` legacy `src/index.ts` accessor hooks | `packages/modules/sensors/facade/lynx.ts` + `facade/nitro.ts` (sync getters nullable records, async getters Promises) | Replaced in place   |
| Legacy sensors autolink fixture                                 | Regenerated autolink fixture plus generated `contract/sensors.contract.test.ts`                                       | Replaced + additive |
| Playground `sensorsInfo` direct native calls                    | Same hook imports `{ sensors } from '@strata/sensors'` and reads availability/accelerometer/gyroscope                 | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set             | Same file now includes `sensors`                                                                                      | Extended            |

No sensors test was removed; the package gained the generated contract suite.

## M3 W3 — audio dual-engine cutover (Class B)

| Legacy coverage                                               | Strata replacement                                                                                                                       | Disposition         |
| ------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/audio` legacy `src/index.ts` accessor hooks | `packages/modules/audio/facade/lynx.ts` + `facade/nitro.ts` (`getStatus`, `play`, `pause`, `setVolume`, `setIsLooping`; `@native Audio`) | Replaced in place   |
| Legacy audio autolink fixture                                 | Regenerated autolink fixture plus generated `contract/audio.contract.test.ts`                                                            | Replaced + additive |
| Playground `audioInfo` direct native calls                    | Same hook imports `{ audio } from '@strata/audio'` and drives status/play/pause/volume/looping                                           | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set           | Same file now includes `audio`                                                                                                           | Extended            |

No audio test was removed; the package gained the generated contract suite.

## M3 W3 — brightness + screen-orientation dual-engine cutovers (Class B)

| Legacy coverage                                                            | Strata replacement                                                                                                                 | Disposition         |
| -------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/brightness` legacy `src/index.ts` accessor hooks         | `packages/modules/brightness/facade/lynx.ts` + `facade/nitro.ts` (11 methods; async brightness reads `Promise<string>` per facade) | Replaced in place   |
| `packages/modules/screen-orientation` legacy `src/index.ts` accessor hooks | `packages/modules/screen-orientation/facade/lynx.ts` + `facade/nitro.ts` (11 methods; async getters per facade)                    | Replaced in place   |
| Legacy brightness/screen-orientation autolink fixtures                     | Regenerated autolink fixtures plus generated contracts                                                                             | Replaced + additive |
| Playground `brightnessInfo` / `screenOrientationInfo` calls                | Both hooks import from `@strata/brightness` / `@strata/screen-orientation` and read the sync getters                               | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                        | Same file now includes `brightness` and `screen-orientation`                                                                       | Extended            |

No brightness or screen-orientation test was removed; both packages gained generated contract suites.

## M3 W3 — haptics package cutover (M1 pilot spec)

| Legacy coverage                                                 | Strata replacement                                                                                                                                           | Disposition         |
| --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------- |
| `packages/modules/haptics` legacy `src/index.ts` accessor hooks | `packages/modules/haptics/facade/lynx.ts` + `facade/nitro.ts` from the pre-existing M1 pilot spec (`impact`, `notification`, `selection`, `supportsHaptics`) | Replaced in place   |
| Legacy haptics autolink fixture                                 | Regenerated autolink fixture plus generated `contract/haptics.contract.test.ts`                                                                              | Replaced + additive |
| Playground workspace dependency                                 | `@lynxpo/mods-haptics` → `@strata/haptics` (the showcase hook makes no native calls)                                                                         | Swapped             |
| `publish-readiness.test.ts` dual-engine package set             | Same file now includes `haptics`                                                                                                                             | Extended            |

Registry entry hand-updated to the pilot method names (`impactAsync` → `impact`, +`supportsHaptics`) since `scripts/gen_registry` is not in-tree.

No haptics test was removed; the package gained the generated contract suite.

## M3 W3 — cellular dual-engine cutover (Class B)

| Legacy coverage                                                  | Strata replacement                                                                                    | Disposition         |
| ---------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/cellular` legacy `src/index.ts` accessor hooks | `packages/modules/cellular/facade/lynx.ts` + `facade/nitro.ts` (10 methods; async returns per facade) | Replaced in place   |
| Legacy cellular autolink fixture                                 | Regenerated autolink fixture plus generated `contract/cellular.contract.test.ts`                      | Replaced + additive |
| Playground `cellularInfo` direct native calls                    | Same hook imports `{ cellular } from '@strata/cellular'` and reads carrier/generation fields          | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set              | Same file now includes `cellular`                                                                     | Extended            |

No cellular test was removed; the package gained the generated contract suite.

## M3 W3 — constants + font dual-engine cutovers (Class B)

| Legacy coverage                                                   | Strata replacement                                                                                                                   | Disposition         |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ | ------------------- |
| `packages/modules/constants` legacy `src/index.ts` accessor hooks | `packages/modules/constants/facade/lynx.ts` + `facade/nitro.ts` (8 methods; `systemFonts` string array per facade)                   | Replaced in place   |
| `packages/modules/font` legacy `src/index.ts` accessor hooks      | `packages/modules/font/facade/lynx.ts` + `facade/nitro.ts` (4 methods; `loadAsync` sync void per facade)                             | Replaced in place   |
| Legacy constants/font autolink fixtures                           | Regenerated autolink fixtures plus generated contracts                                                                               | Replaced + additive |
| Playground `constantsInfo` / `fontInfo` calls                     | Both hooks import from `@strata/constants` / `@strata/font` (the font load action's dynamic `require` becomes a typed instance call) | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set               | Same file now includes `constants` and `font`                                                                                        | Extended            |

No constants or font test was removed; both packages gained generated contract suites.

## M3 W3 — asset + localization dual-engine cutovers (Class B)

| Legacy coverage                                                      | Strata replacement                                                                                                              | Disposition         |
| -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/asset` legacy `src/index.ts` accessor hooks        | `packages/modules/asset/facade/lynx.ts` + `facade/nitro.ts` (3 sync methods despite `Async` names, per facade; `@native Asset`) | Replaced in place   |
| `packages/modules/localization` legacy `src/index.ts` accessor hooks | `packages/modules/localization/facade/lynx.ts` + `facade/nitro.ts` (2 record-array getters)                                     | Replaced in place   |
| Legacy asset/localization autolink fixtures                          | Regenerated autolink fixtures plus generated contracts                                                                          | Replaced + additive |
| Playground `assetInfo` / `localizationInfo` calls                    | Both hooks import from `@strata/asset` / `@strata/localization` and read synchronously                                          | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                  | Same file now includes `asset` and `localization`                                                                               | Extended            |

No asset or localization test was removed; both packages gained generated contract suites.

## M3 W3 — app-integrity + auth-session dual-engine cutovers (Class B)

| Legacy coverage                                                       | Strata replacement                                                                                                                                            | Disposition         |
| --------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/app-integrity` legacy `src/index.ts` accessor hooks | `packages/modules/app-integrity/facade/lynx.ts` + `facade/nitro.ts` (sync availability/codeHash per facade; callback token → Promise; `@native AppIntegrity`) | Replaced in place   |
| `packages/modules/auth-session` legacy `src/index.ts` accessor hooks  | `packages/modules/auth-session/facade/lynx.ts` + `facade/nitro.ts` (3 sync methods per facade; `@native AuthSession`)                                         | Replaced in place   |
| Legacy app-integrity/auth-session autolink fixtures                   | Regenerated autolink fixtures plus generated contracts                                                                                                        | Replaced + additive |
| Playground `app-integrityInfo` / `auth-sessionInfo` calls             | Both hooks import from `@strata/app-integrity` / `@strata/auth-session` (token read now awaited)                                                              | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                   | Same file now includes `app-integrity` and `auth-session`                                                                                                     | Extended            |

No app-integrity or auth-session test was removed; both packages gained generated contract suites.

## M3 W3 — background-fetch + background-task dual-engine cutovers (Class B)

| Legacy coverage                                                          | Strata replacement                                                                                                                             | Disposition         |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/background-fetch` legacy `src/index.ts` accessor hooks | `packages/modules/background-fetch/facade/lynx.ts` + `facade/nitro.ts` (sync per facade; `@permission ios:UIBackgroundModes` from frozen data) | Replaced in place   |
| `packages/modules/background-task` legacy `src/index.ts` accessor hooks  | `packages/modules/background-task/facade/lynx.ts` + `facade/nitro.ts` (all sync per facade)                                                    | Replaced in place   |
| Legacy background-fetch/background-task autolink fixtures                | Regenerated autolink fixtures plus generated contracts                                                                                         | Replaced + additive |
| Playground `backgroundFetchInfo` / `backgroundTaskInfo` calls            | Both hooks import from `@strata/background-fetch` / `@strata/background-task`                                                                  | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                      | Same file now includes `background-fetch` and `background-task`                                                                                | Extended            |

No background-fetch or background-task test was removed; both packages gained generated contract suites.

## M3 W3 — document-picker + screen-capture dual-engine cutovers (Class B)

| Legacy coverage                                                         | Strata replacement                                                                                                  | Disposition         |
| ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/document-picker` legacy `src/index.ts` accessor hooks | `packages/modules/document-picker/facade/lynx.ts` + `facade/nitro.ts` (sync per facade; `@native DocumentPicker`)   | Replaced in place   |
| `packages/modules/screen-capture` legacy `src/index.ts` accessor hooks  | `packages/modules/screen-capture/facade/lynx.ts` + `facade/nitro.ts` (all sync per facade; `@native ScreenCapture`) | Replaced in place   |
| Legacy document-picker/screen-capture autolink fixtures                 | Regenerated autolink fixtures plus generated contracts                                                              | Replaced + additive |
| Playground `documentPickerInfo` / `screenCaptureInfo` calls             | Both hooks import from `@strata/document-picker` / `@strata/screen-capture` and read synchronously                  | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                     | Same file now includes `document-picker` and `screen-capture`                                                       | Extended            |

No document-picker or screen-capture test was removed; both packages gained generated contract suites.

## M3 W3 — mail-composer + sharing dual-engine cutovers (Class B)

| Legacy coverage                                                       | Strata replacement                                                                                                   | Disposition         |
| --------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/mail-composer` legacy `src/index.ts` accessor hooks | `packages/modules/mail-composer/facade/lynx.ts` + `facade/nitro.ts` (5 methods incl. drift-corrected `composeAsync`) | Replaced in place   |
| `packages/modules/sharing` legacy `src/index.ts` accessor hooks       | `packages/modules/sharing/facade/lynx.ts` + `facade/nitro.ts` (sync per facade; `@native Sharing`)                   | Replaced in place   |
| Legacy mail-composer/sharing autolink fixtures                        | Regenerated autolink fixtures plus generated contracts                                                               | Replaced + additive |
| Playground `mailComposerInfo` / `sharingInfo` calls                   | Both hooks import from `@strata/mail-composer` / `@strata/sharing`                                                   | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                   | Same file now includes `mail-composer` and `sharing`                                                                 | Extended            |

No mail-composer or sharing test was removed; both packages gained generated contract suites.

## M3 W3 — navigation-bar + print dual-engine cutovers (Class B)

| Legacy coverage                                                        | Strata replacement                                                                                          | Disposition         |
| ---------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/navigation-bar` legacy `src/index.ts` accessor hooks | `packages/modules/navigation-bar/facade/lynx.ts` + `facade/nitro.ts` (`@native NavigationBar`)              | Replaced in place   |
| `packages/modules/print` legacy `src/index.ts` accessor hooks          | `packages/modules/print/facade/lynx.ts` + `facade/nitro.ts` (sync `printAsync` per facade; `@native Print`) | Replaced in place   |
| Legacy navigation-bar/print autolink fixtures                          | Regenerated autolink fixtures plus generated contracts                                                      | Replaced + additive |
| Playground `navigationBarInfo` / `printInfo` calls                     | Both hooks import from `@strata/navigation-bar` / `@strata/print`                                           | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                    | Same file now includes `navigation-bar` and `print`                                                         | Extended            |

No navigation-bar or print test was removed; both packages gained generated contract suites.

## M3 W3 — quick-actions + sms dual-engine cutovers (Class B)

| Legacy coverage                                                       | Strata replacement                                                                                             | Disposition         |
| --------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/quick-actions` legacy `src/index.ts` accessor hooks | `packages/modules/quick-actions/facade/lynx.ts` + `facade/nitro.ts` (typed shortcut arrays)                    | Replaced in place   |
| `packages/modules/sms` legacy `src/index.ts` accessor hooks           | `packages/modules/sms/facade/lynx.ts` + `facade/nitro.ts` (Android-only `@permission SEND_SMS`; `@native Sms`) | Replaced in place   |
| Legacy quick-actions/sms autolink fixtures                            | Regenerated autolink fixtures plus generated contracts                                                         | Replaced + additive |
| Playground `smsInfo` call                                             | Hook imports `{ sms } from '@strata/sms'` (no quick-actions showcase hook exists)                              | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                   | Same file now includes `quick-actions` and `sms`                                                               | Extended            |

No quick-actions or sms test was removed; both packages gained generated contract suites.

## M3 W3 — link-preview + network-addons dual-engine cutovers (Class B)

| Legacy coverage                                                        | Strata replacement                                                                                                  | Disposition         |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/link-preview` legacy `src/index.ts` accessor hooks   | `packages/modules/link-preview/facade/lynx.ts` + `facade/nitro.ts` (1 async method; no playground hook exists)      | Replaced in place   |
| `packages/modules/network-addons` legacy `src/index.ts` accessor hooks | `packages/modules/network-addons/facade/lynx.ts` + `facade/nitro.ts` (all sync per facade; `@native NetworkAddons`) | Replaced in place   |
| Legacy link-preview/network-addons autolink fixtures                   | Regenerated autolink fixtures plus generated contracts                                                              | Replaced + additive |
| Playground `network-addonsInfo` call                                   | Hook imports `{ networkAddons } from '@strata/network-addons'` and reads synchronously                              | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                    | Same file now includes `link-preview` and `network-addons`                                                          | Extended            |

No link-preview or network-addons test was removed; both packages gained generated contract suites.

## M3 W3 — receive-sharing + task-manager dual-engine cutovers (Class B)

| Legacy coverage                                                         | Strata replacement                                                                                                   | Disposition         |
| ----------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/receive-sharing` legacy `src/index.ts` accessor hooks | `packages/modules/receive-sharing/facade/lynx.ts` + `facade/nitro.ts` (shapes per facade; no playground hook exists) | Replaced in place   |
| `packages/modules/task-manager` legacy `src/index.ts` accessor hooks    | `packages/modules/task-manager/facade/lynx.ts` + `facade/nitro.ts` (all sync per facade; `@native TaskManager`)      | Replaced in place   |
| Legacy receive-sharing/task-manager autolink fixtures                   | Regenerated autolink fixtures plus generated contracts                                                               | Replaced + additive |
| Playground `taskManagerInfo` call                                       | Hook imports `{ taskManager } from '@strata/task-manager'` and reads synchronously                                   | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                     | Same file now includes `receive-sharing` and `task-manager`                                                          | Extended            |

No receive-sharing or task-manager test was removed; both packages gained generated contract suites.

## M3 W3 — updates + tracking-transparency dual-engine cutovers (Class B)

| Legacy coverage                                                               | Strata replacement                                                                                                                                                           | Disposition         |
| ----------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/updates` legacy `src/index.ts` accessor hooks               | `packages/modules/updates/facade/lynx.ts` + `facade/nitro.ts` (5 async methods; no playground hook exists)                                                                   | Replaced in place   |
| `packages/modules/tracking-transparency` legacy `src/index.ts` accessor hooks | `packages/modules/tracking-transparency/facade/lynx.ts` + `facade/nitro.ts` (sync strings; `@permission ios:NSUserTrackingUsageDescription`; `@native TrackingTransparency`) | Replaced in place   |
| Legacy updates/tracking-transparency autolink fixtures                        | Regenerated autolink fixtures plus generated contracts                                                                                                                       | Replaced + additive |
| Playground `trackingTransparencyInfo` call                                    | Hook imports `{ trackingTransparency } from '@strata/tracking-transparency'` and reads synchronously                                                                         | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                           | Same file now includes `updates` and `tracking-transparency`                                                                                                                 | Extended            |

No updates or tracking-transparency test was removed; both packages gained generated contract suites.

## M3 W3 — video + video-thumbnails dual-engine cutovers (Class B)

| Legacy coverage                                                          | Strata replacement                                                                                                  | Disposition         |
| ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `packages/modules/video` legacy `src/index.ts` accessor hooks            | `packages/modules/video/facade/lynx.ts` + `facade/nitro.ts` (`@native Video`)                                       | Replaced in place   |
| `packages/modules/video-thumbnails` legacy `src/index.ts` accessor hooks | `packages/modules/video-thumbnails/facade/lynx.ts` + `facade/nitro.ts` (sync per facade; `@native VideoThumbnails`) | Replaced in place   |
| Legacy video/video-thumbnails autolink fixtures                          | Regenerated autolink fixtures plus generated contracts                                                              | Replaced + additive |
| Playground `videoInfo` / `videoThumbnailsInfo` calls                     | Both hooks import from `@strata/video` / `@strata/video-thumbnails` and read synchronously                          | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                      | Same file now includes `video` and `video-thumbnails`                                                               | Extended            |

No video or video-thumbnails test was removed; both packages gained generated contract suites.

## M3 W4 — apple-authentication + live-photo dual-engine cutovers (Class B, final modules)

| Legacy coverage                                                              | Strata replacement                                                                                                                                                             | Disposition         |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------- |
| `packages/modules/apple-authentication` legacy `src/index.ts` accessor hooks | `packages/modules/apple-authentication/facade/lynx.ts` + `facade/nitro.ts` (sync availability per facade; callback credential/state → Promises; `@native AppleAuthentication`) | Replaced in place   |
| `packages/modules/live-photo` legacy `src/index.ts` accessor hooks           | `packages/modules/live-photo/facade/lynx.ts` + `facade/nitro.ts` (async booleans per types; `@native LivePhoto`)                                                               | Replaced in place   |
| Legacy apple-authentication/live-photo autolink fixtures                     | Regenerated autolink fixtures plus generated contracts                                                                                                                         | Replaced + additive |
| Playground `apple-authenticationInfo` / `live-photoInfo` calls               | Both hooks import from `@strata/apple-authentication` / `@strata/live-photo` and await the async reads                                                                         | Rewritten           |
| `publish-readiness.test.ts` dual-engine package set                          | Same file now includes `apple-authentication` and `live-photo` — all 66 modules migrated                                                                                       | Extended            |

No apple-authentication or live-photo test was removed; both packages gained generated contract suites.

## M3 W3/W4 — host views Class-C skeletons + dual registration maps

| Legacy coverage                                                     | Strata replacement                                                                                                                                                                                                     | Disposition      |
| ------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| 13 ObjC host views (LYNX_PROP_SETTER props + LYNX_LAZY_REGISTER_UI) | `packages/playground/views/spec/view-*.spec.ts` Class-C specs + generated Swift/Kotlin prop skeletons and `registration.json` dual-engine maps under `packages/playground/views/<module>/`                             | Skeletonized     |
| Codegen view pipeline (skeleton-only, golden-tested)                | Collision fix: `tintColor`/`backgroundColor` props suffix to `*Value` in Swift (UIView ownership), unit-tested; all 13 Swift skeletons verified with `swiftc -typecheck`, Kotlin skeletons compile against android.jar | Fixed + verified |

No view test was removed (none existed); golden fixtures now cover 79 modules (66 + 13 views).

## M4 — @strata/react helpers, generated docs, linear-gradient rendering pilot

| Legacy coverage                                               | Strata replacement                                                                                                                                                       | Disposition    |
| ------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------- |
| Per-module hand-rolled `use*` loading/error hooks             | `@strata/react` (`packages/react`): `useResource` + Suspense-shaped `createResource`, with contract tests mocking `@lynx-js/react`                                       | Added          |
| No generated API reference                                    | `strata-codegen` emits `docs/<module>.md` per spec (79 golden pages); `scripts/gen-docs.mjs` collects them into `apps/docs/` + index                                     | Added          |
| ObjC `LynxpoLinearGradient` rendering (CAGradientLayer + hex) | Generator template keyed on `StrataLinearGradientView` (Swift port verified by `swiftc -typecheck`; Kotlin `GradientDrawable` port compiles vs android.jar; unit-tested) | Ported (pilot) |
| View contract suites (empty, 0 methods)                       | Generator now skips contract artifacts for Class-C specs (empty suites failed vitest discovery); coverage is golden byte-comparison                                      | Fixed          |

No test was removed; the suite gained `@strata/react` resource tests. Remaining 12 views stay prop-only skeletons until their templates land (M4 hardening continues).

## M5 — strata-prebuild emission + check gate

| Legacy coverage                                                   | Strata replacement                                                                                                                                                             | Disposition |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------- |
| Call-site permission scraping (legacy android-permissions plugin) | Manifest-driven injection from spec `@permission` annotations validated against frozen `docs/permissions/` data (`crates/strata-prebuild`)                                     | Replaced    |
| Hand-maintained plist/manifest snippets                           | Generated `apps/prebuild/` baseline (Info.plist via plist merge, AndroidManifest via quick-xml-validated merge, Package.swift, settings.gradle.kts), gated by `check:prebuild` | Added       |

No test was removed; strata-prebuild unit tests cover frozen validation, merge preservation, and idempotency.

## M6 — strata-router + strata-cli

| Legacy coverage                                               | Strata replacement                                                                                                                                             | Disposition |
| ------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| No static routing surface (playground entries are hand-wired) | `crates/strata-router`: app/ → `routes.manifest.json` + typed `strata:routes` d.ts, unit-tested conventions (index/layout/groups/dynamic/catch-all/duplicates) | Added       |
| Scattered codegen/prebuild invocations                        | `crates/strata-cli` (`strata` binary): generate/migrate/prebuild/routes/doctor over the compiler crates; `go` is an honest M7 stub                             | Added       |
| Router example baseline                                       | Committed `apps/router-example/` fixture app + generated manifest/d.ts, drift-gated by `check:routes` and `strata doctor`                                      | Added       |

No test was removed; the suite gained router + CLI pin-check tests.

## M4 — host-view rendering templates (all 13)

| Legacy coverage                                    | Strata replacement                                                                                                                                                                             | Disposition |
| -------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| ObjC host-view rendering (`Lynxpo*.m` inner views) | Generator rendering templates for all 13 views (Swift ports verified by `swiftc -typecheck`; Kotlin ports compile vs android.jar), incl. collision-suffix handling for UIView-owned prop names | Ported      |
| Empty contract suites for 0-method view specs      | Generator skips contract artifacts for Class-C specs (golden byte-comparison is the view gate)                                                                                                 | Fixed       |

No test was removed; codegen unit tests gained collision/template assertions.

## M7 — Strata Go shell baseline

| Legacy coverage                                                  | Strata replacement                                                                                                                                                                     | Disposition |
| ---------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Hand-maintained host project config (pins/permissions scattered) | `strata go init` generated baseline in `apps/go/` (manifest w/ engine pins + 66 modules + 13 views; merged plist/manifest; SPM/Gradle skeletons), drift-gated by `check:go` + `doctor` | Added       |
| `strata go` stub                                                 | Real `go` subcommand in `strata-cli` (init/check) over the prebuild permission pipeline + PINS; unit-tested plan rendering                                                             | Implemented |

No test was removed; the suite gained a CLI go-plan unit test. Full Xcode/Gradle projects, release artifacts, QR dev-server, and in-app bench remain M7 integration steps (legacy shells stay runnable).

## M8 — Expo-gap expansion (new modules)

| Legacy coverage                                     | Strata replacement                                                                                                                                          | Disposition |
| --------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| No Expo Barometer equivalent in the 66              | New `@strata/barometer`: spec + `crates/strata-m-barometer` portable core (pressure normalization/altitude), generated dual-engine package + contract suite | Added       |
| `publish-readiness.test.ts` dual-engine package set | Same file now includes `barometer`                                                                                                                          | Extended    |

New-module authoring cost: spec + `core.rs` are the only authored files (gate: ≤ 2); everything else is generated. No test was removed.

## M8 — pedometer new module; sensor-family tranche continues

| Legacy coverage                                     | Strata replacement                                                                                                                                                                                                                        | Disposition |
| --------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| No Expo Pedometer equivalent in the 66              | New `@strata/pedometer`: spec + `crates/strata-m-pedometer` portable core (ISO-range step aggregation, stride distance), generated dual-engine package + contract suite; Android-only `@permission ACTIVITY_RECOGNITION` from frozen data | Added       |
| Playground registry (66 entries)                    | Hand-added `pedometer` registry entry (generator script not in-tree; same precedent as haptics/barometer)                                                                                                                                 | Extended    |
| `publish-readiness.test.ts` dual-engine package set | Same file now includes `pedometer`                                                                                                                                                                                                        | Extended    |

New-module authoring cost: spec + `core.rs` only (gate: ≤ 2). No test was removed.

## M8 — magnetometer new module

| Legacy coverage                                     | Strata replacement                                                                                                                                                    | Disposition |
| --------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| No Expo Magnetometer equivalent in the 66           | New `@strata/magnetometer`: spec + `crates/strata-m-magnetometer` portable core (µT normalization, strength, heading), generated dual-engine package + contract suite | Added       |
| Playground registry (67 entries)                    | Hand-added `magnetometer` registry entry (same precedent as barometer/pedometer)                                                                                      | Extended    |
| `publish-readiness.test.ts` dual-engine package set | Same file now includes `magnetometer`                                                                                                                                 | Extended    |

New-module authoring cost: spec + `core.rs` only (gate: ≤ 2). No test was removed.

## M8 — light-sensor + device-motion new modules (sensor family complete)

| Legacy coverage                                        | Strata replacement                                                                                                                                                              | Disposition |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| No Expo LightSensor/DeviceMotion equivalents in the 66 | New `@strata/light-sensor` + `@strata/device-motion`: specs + portable cores (lux buckets; vector/quaternion/pitch-roll math), generated dual-engine packages + contract suites | Added       |
| Playground registry (69 entries)                       | Hand-added `light-sensor` + `device-motion` registry entries (same precedent as earlier M8 modules)                                                                             | Extended    |
| `publish-readiness.test.ts` dual-engine package set    | Same file now includes `light-sensor` and `device-motion`                                                                                                                       | Extended    |

New-module authoring cost: spec + `core.rs` only per module (gate: ≤ 2). No test was removed.

## M8 — local-notifications new module (scheduling core)

| Legacy coverage                                                                       | Strata replacement                                                                                                                                                                                                                                 | Disposition |
| ------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| No Expo Notifications scheduling equivalent in the 66 (permissions/token subset only) | New `@strata/local-notifications`: spec + `crates/strata-m-local-notifications` portable core (trigger parsing/next-fire UTC math, registry, badge), generated dual-engine package + contract suite; Android-only `@permission POST_NOTIFICATIONS` | Added       |
| Playground registry (71 entries)                                                      | Hand-added `localNotifications` registry entry (same precedent as earlier M8 modules)                                                                                                                                                              | Extended    |
| `publish-readiness.test.ts` dual-engine package set                                   | Same file now includes `local-notifications`                                                                                                                                                                                                       | Extended    |

New-module authoring cost: spec + `core.rs` only (gate: ≤ 2). No test was removed.

## M8 — audio-recorder new module

| Legacy coverage                                                     | Strata replacement                                                                                                                                                                                                                        | Disposition |
| ------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| No Expo Audio recorder equivalent in the 66 (playback-only `audio`) | New `@strata/audio-recorder`: spec + `crates/strata-m-audio-recorder` portable core (options validation, session state machine, metering), generated dual-engine package + contract suite; mic `@permission` annotations from frozen data | Added       |
| Playground registry (71 entries)                                    | Hand-added `audioRecorder` registry entry (same precedent as earlier M8 modules)                                                                                                                                                          | Extended    |
| `publish-readiness.test.ts` dual-engine package set                 | Same file now includes `audio-recorder`                                                                                                                                                                                                   | Extended    |

New-module authoring cost: spec + `core.rs` only (gate: ≤ 2). No test was removed.

## M8 — age-range + hinge new modules

| Legacy coverage                                     | Strata replacement                                                                                                                                                              | Disposition |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| No Expo AgeRange/Hinge equivalents in the 66        | New `@strata/age-range` + `@strata/hinge`: specs + portable cores (threshold/response validation; angle/status normalization), generated dual-engine packages + contract suites | Added       |
| Playground registry (73 entries)                    | Hand-added `ageRange` + `hinge` registry entries (same precedent as earlier M8 modules)                                                                                         | Extended    |
| `publish-readiness.test.ts` dual-engine package set | Same file now includes `age-range` and `hinge`                                                                                                                                  | Extended    |

New-module authoring cost: spec + `core.rs` only per module (gate: ≤ 2). No test was removed.

## M8 — thresholds + publish staging

| Legacy coverage               | Strata replacement                                                                                                                                                                             | Disposition |
| ----------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Vitest thresholds 60/60/60/50 | Raised to 80/80/80/80 (actuals 90.1/92/87.5/89.7, verified via `pnpm test:cov`)                                                                                                                | Raised      |
| Unpublished changeset train   | Train staged against all `@strata/*` packages; execution deferred (scope ownership unverified — `@strata/react` is npm 404 — and credentials are owner-held); `ship.toml` records the delivery | Staged      |

No test was removed.

## M4 — generated per-module React hooks

| Legacy coverage                                                                                     | Strata replacement                                                                                                                                             | Disposition |
| --------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Hand-written per-module `use*` hooks in legacy facades + playground-local hooks                     | Generated `react/<module>.ts` per package (one `use<Method>` per spec method over `@strata/react` `useResource`, exported via `./react` subpath), golden-gated | Added       |
| Stale autolink bindings in 5 modules (clipboard, env-info, intent-launcher, network, splash-screen) | Regenerated bindings from current specs (check-codegen caught the drift)                                                                                       | Fixed       |

No test was removed; hook files are typechecked via per-module tsconfig `react` include + self-name `paths` mapping, and built by a third rslib entry per package.

## M5 remainder — valibot config layer + Android library budgets

| Legacy coverage             | Strata replacement                                                                                                                          | Disposition |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Hand-maintained config JSON | `strata.config.ts` valibot schema compiled by `scripts/gen-config.mjs` to `strata.config.json`, drift-gated by `check:config`               | Added       |
| No .so size tracking        | `scripts/android-libs.mjs` cargo-ndk builds (22 cores, arm64-v8a) + `bench/android-libs.json` budgets, gated by `check:android-libs` (+10%) | Added       |

No test was removed.

## Native integration (Android) — legacy Java twins adapted to regenerated specs

| Legacy coverage                                                                       | Strata replacement                                                                                                                                                                                                                                  | Disposition   |
| ------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------- |
| Legacy Java twins predating regenerated autolink specs (11 modules failed to compile) | Signatures adapted to generated specs: Promise methods return `Object`, callback forms return results directly, haptics rewritten to the pilot string API against `com.strata.haptics` spec. `pnpm check:native:android` green (both Gradle builds) | Adapted       |
| iOS ObjC twins vs regenerated headers                                                 | Deferred to the integration tranche with CI verification: no simulator runtime exists in this environment (`check:native:ios` cannot run locally); ObjC follows the same adaptation pattern when CI runs it                                         | Deferred (CI) |

No test was removed.

## M7 — Strata Go full project skeletons

| Legacy coverage                                    | Strata replacement                                                                                                                                                   | Disposition   |
| -------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------- |
| Seed baseline only (manifests/SPM/Gradle settings) | Generated Android app module + iOS sources (`strata go`), drift-gated; `gradlew :app:assembleDebug` produces `app-debug.apk`, Swift sources pass `swiftc -typecheck` | Added         |
| No Xcode project                                   | Deferred to CI (SPM-first per D-5; no simulator runtime locally) — documented, not stubbed silently                                                                  | Deferred (CI) |

No test was removed.

## M7 — Strata Go dev server (bundle + QR flows)

| Legacy coverage                                       | Strata replacement                                                                                                                                                                                                      | Disposition |
| ----------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Ad-hoc host bundle copying + manual QR-less URL entry | `@strata/go-server`: HTTP dev server (`/health`, `/manifest`, `/bundles/*` from playground dist, `/lynx` QR with fullscreen/napi params, `/nitro` Metro QR), unit-tested incl. traversal rejection; live smoke-verified | Added       |

No test was removed; the suite gained go-server endpoint tests.

## M7 — bench regression gate + in-Go bench endpoint

| Legacy coverage                                                                                          | Strata replacement                                                                                                                                                                               | Disposition   |
| -------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------- |
| `apps/bench/run.mjs` overwrote baseline unconditionally (and its main-hop scan broke after spec renames) | Scan fixed to module glue dirs (skip only when no impl sources exist); new `--check` mode regenerates to temp and fails on >20% regression per metric, main-hop must stay 0 (`pnpm bench:check`) | Fixed + gated |
| No in-host facade timings                                                                                | `@strata/go-server` `GET /bench`: host-process mock-native facade dispatch timings (empty call, 1 KiB secure-store round-trip), endpoint-tested                                                  | Added         |

No test was removed; the suite gained a go-server bench endpoint test.

## Native integration (iOS) — ObjC twins adapted, syntax-verified

| Legacy coverage                                            | Strata replacement                                                                                                                                                                                                                                                                        | Disposition        |
| ---------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------ |
| Legacy ObjC twins predating regenerated specs (11 modules) | Signatures adapted mirroring Android: Promise methods return `id`, callback forms return results directly, launches return honest pending-integration errors, haptics rewritten to pilot API. All 11 files pass `clang -fsyntax-only` against generated headers (check-glue stub pattern) | Adapted + verified |
| Full iOS host build (`check:native:ios`)                   | Blocked locally: no simulator runtime installed (platform download in flight); CI remains the full-build gate                                                                                                                                                                             | Deferred (CI)      |

No test was removed.

## Native integration — com.strata.* namespace cutover

| Legacy coverage                                            | Strata replacement                                                                                                                                                                              | Disposition |
| ---------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Generated specs under `com.lynxpo.*` packages (74 modules) | Spec `@native-package` flipped to `com.strata.*`; generated Java specs relocated, twin imports repointed (64 files), old generated dirs removed. `pnpm check:native:android` green post-cutover | Cut over    |
| iOS generated headers                                      | Paths unchanged (`ios/src/generated`); manifests now carry `com.strata.*` names (publish-readiness regex already allows both)                                                                   | Cut over    |

No test was removed.

## M4 — screenshot parity gate (harness ready, CI-activated)

| Legacy coverage                 | Strata replacement                                                                                                                                                                                                                    | Disposition      |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| No visual regression gate       | `scripts/screenshot-check.mjs`: runtime-guarded host build + simulator capture + PNG pixel-diff (≤2% budget) vs `apps/go/screenshots/` goldens; exits 2 fast with guidance when no runtime exists (verified locally), 1 on regression | Added (CI-gated) |
| All 66 iOS twins (syntax-level) | `clang -fsyntax-only` sweep over every module `.m` against regenerated headers passes (66/66)                                                                                                                                         | Verified         |

No test was removed; first golden capture lands with CI runtime availability.

## Native integration — battery pilot (Swift/Kotlin shims)

| Legacy coverage                | Strata replacement                                                                                                                                                                   | Disposition |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------- |
| Legacy ObjC/Java battery twins | Authored Swift + Kotlin shims implementing the generated specs (`BatteryModule.swift`/`BatteryModule.kt`); legacy twin files deleted                                                 | Replaced    |
| Shim verification              | Swift: `swiftc -typecheck` vs protocol mirror of generated header. Kotlin: aggregate `check:native:android` green. Full iOS host build remains CI-gated (runtime download in flight) | Verified    |

No test was removed.

## Native integration — shim batch 2 (device, network, cellular, constants)

| Legacy coverage                                         | Strata replacement                                                                                                                                                                 | Disposition |
| ------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC twins for device/network/cellular/constants | Authored Swift shims (`<Module>.swift`, `@objc` registration names preserved); legacy `.h/.m` deleted. Android twins already spec-conforming (device already Kotlin) and unchanged | Replaced    |
| Shim verification                                       | Swift: `swiftc -typecheck` vs protocol mirrors of generated headers (4/4). Android aggregate build stays green (untouched)                                                         | Verified    |

No test was removed.

## Native integration — shim batch 3 (document-picker, link-preview, sharing, sms)

| Legacy coverage                             | Strata replacement                                                                                                                    | Disposition |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC stub twins for the four modules | Authored Swift shims preserving stub behavior 1:1 (`@objc` names preserved); legacy `.h/.m` deleted; Android twins already conforming | Replaced    |
| Shim verification                           | Swift: `swiftc -typecheck` vs protocol mirrors (4/4). Android aggregate build untouched/green                                         | Verified    |

No test was removed.

## Native integration — shim batch 4 (background-fetch, print, system-ui, task-manager)

| Legacy coverage                             | Strata replacement                                                                                                                    | Disposition |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC stub twins for the four modules | Authored Swift shims preserving stub behavior 1:1 (`@objc` names preserved); legacy `.h/.m` deleted; Android twins already conforming | Replaced    |
| Shim verification                           | Swift: `swiftc -typecheck` vs protocol mirrors (4/4). Android aggregate build untouched/green                                         | Verified    |

No test was removed.

## Native integration — shim batch 5 (updates, intent-launcher, navigation-bar, status-bar)

| Legacy coverage                             | Strata replacement                                                                                                                    | Disposition |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC stub twins for the four modules | Authored Swift shims preserving stub behavior 1:1 (`@objc` names preserved); legacy `.h/.m` deleted; Android twins already conforming | Replaced    |
| Shim verification                           | Swift: `swiftc -typecheck` vs protocol mirrors (4/4). Android aggregate build untouched/green                                         | Verified    |

No test was removed.

## Native integration — shim batch 6 (receive-sharing, video-thumbnails, web-browser, image-manipulator, linking)

| Legacy coverage                             | Strata replacement                                                                                                                    | Disposition |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC stub twins for the five modules | Authored Swift shims preserving stub behavior 1:1 (`@objc` names preserved); legacy `.h/.m` deleted; Android twins already conforming | Replaced    |
| Shim verification                           | Swift: `swiftc -typecheck` vs protocol mirrors (5/5). Android aggregate build untouched/green                                         | Verified    |

No test was removed.

## Native integration — shim batch 7 (appearance, music-library, background-task, video, image)

| Legacy coverage                        | Strata replacement                                                                                                               | Disposition |
| -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC twins for the five modules | Authored Swift shims preserving behavior 1:1 (`@objc` names preserved); legacy `.h/.m` deleted; Android twins already conforming | Replaced    |
| Shim verification                      | Swift: `swiftc -typecheck` vs protocol mirrors (5/5). Android aggregate build untouched/green                                    | Verified    |

No test was removed.

## Native integration — shim batch 8 (splash-screen, speech, audio, store-review, live-photo, health)

| Legacy coverage                       | Strata replacement                                                                                                                                                                                                         | Disposition |
| ------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC twins for the six modules | Authored Swift shims preserving behavior 1:1 (`@objc` names preserved); legacy `.h/.m` deleted; Android twins already conforming. Store-review uses the scene-based `requestReview(in:)` (legacy call deprecated upstream) | Replaced    |
| Shim verification                     | Swift: `swiftc -typecheck -warnings-as-errors` vs protocol mirrors (6/6). Android aggregate build untouched/green                                                                                                          | Verified    |

No test was removed.

## Native integration — shim batch 9 (sqlite, keep-awake, quick-actions, clipboard, network-addons, screen-capture, font)

| Legacy coverage                         | Strata replacement                                                                                                                                                                                              | Disposition |
| --------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC twins for the seven modules | Authored Swift shims preserving behavior 1:1 (`@objc` names preserved); legacy `.h/.m` deleted; Android twins already conforming. Stateful twins keep their in-memory state (sqlite demo rows, font loaded set) | Replaced    |
| Shim verification                       | Swift: `swiftc -typecheck -warnings-as-errors` vs protocol mirrors (7/7). Android aggregate build untouched/green                                                                                               | Verified    |

No test was removed.

## Native integration — shim batch 10 (auth-session, app-integrity, media-library, calendar, contacts, mail-composer, haptics)

| Legacy coverage                         | Strata replacement                                                                                                                                                                                                                                                                           | Disposition |
| --------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC twins for the seven modules | Authored Swift shims preserving behavior 1:1 (`@objc` names preserved); legacy `.h/.m` deleted; Android twins already conforming. Media-library pre-iOS-14 status reads undetermined (access-level APIs deprecated upstream); mail-composer compose is now registered per the generated spec | Replaced    |
| Shim verification                       | Swift: `swiftc -typecheck -warnings-as-errors` vs protocol mirrors (7/7). Android aggregate build untouched/green                                                                                                                                                                            | Verified    |

No test was removed.

## Native integration — shim batch 11 (tracking-transparency, asset, env-info, application, location, brightness)

| Legacy coverage                       | Strata replacement                                                                                                                                                                                                                      | Disposition |
| ------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC twins for the six modules | Authored Swift shims preserving behavior 1:1 (`@objc` names preserved); legacy `.h/.m` deleted; Android twins already conforming. Application completes the generated spec (`androidId` empty on iOS, last-update mirrors install time) | Replaced    |
| Shim verification                     | Swift: `swiftc -typecheck -warnings-as-errors` vs protocol mirrors (6/6). Android aggregate build untouched/green                                                                                                                       | Verified    |

No test was removed.

## Native integration — shim batch 12 (standard-web-crypto, notifications, apple-authentication, secure-store, sensors, crypto)

| Legacy coverage                       | Strata replacement                                                                                                                                                                                                                                                    | Disposition |
| ------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC twins for the six modules | Authored Swift shims preserving behavior 1:1 (`@objc` names preserved); legacy `.h/.m` deleted; Android twins already conforming. Digests via CryptoKit (SHA1 under `Insecure`); secure-store keeps the legacy keychain service string so stored items stay reachable | Replaced    |
| Shim verification                     | Swift: `swiftc -typecheck -warnings-as-errors` vs protocol mirrors (6/6). Android aggregate build untouched/green                                                                                                                                                     | Verified    |

No test was removed.

## Native integration — shim batch 13 (localization, screen-orientation, blob, local-authentication, file-system, camera, image-picker)

| Legacy coverage                                           | Strata replacement                                                                                                                                                                                                                                                                              | Disposition |
| --------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC twins for the seven modules (last ObjC twins) | Authored Swift shims preserving behavior 1:1 (`@objc` names preserved); legacy `.h/.m` deleted — zero ObjC twins remain; Android twins already conforming. Camera discovery uses modern DiscoverySession; image-picker drops dead presentation machinery (launches stay honest pending records) | Replaced    |
| Shim verification                                         | Swift: `swiftc -typecheck -warnings-as-errors` vs protocol mirrors (7/7). Android aggregate build untouched/green                                                                                                                                                                               | Verified    |

No test was removed.

## Native integration — batch 14 (M8 modules: age-range, audio-recorder, barometer, device-motion, hinge, light-sensor, local-notifications, magnetometer, pedometer)

| Legacy coverage                         | Strata replacement                                                                                                                                                                                                                                                                                                                                                        | Disposition |
| --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| No iOS twin existed (M8 spec+core only) | Authored Swift shims implementing the generated specs (`@objc` names preserved): CMAltimeter/CMMotionManager/CMPedometer hardware checks, AVAudioRecorder interim recorder, UNUserNotificationCenter scheduling (JSON request parse), honest unavailable for light-sensor/hinge/age-signals. Every one of the 75 modules now has a Swift iOS shim; zero ObjC twins remain | Added       |
| Shim verification                       | Swift: `swiftc -typecheck -warnings-as-errors` vs protocol mirrors (9/9). Android/host autolink wiring for the M8 set is a noted follow-up (modules not yet registered in the host on either platform)                                                                                                                                                                    | Verified    |

No test was removed.

## Native integration — full iOS host build green (local)

| Legacy coverage                                         | Strata replacement                                                                                                                                                                                                                                                                                                                            | Disposition |
| ------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Legacy ObjC twins + host Pods projects referencing them | All 75 modules are authored Swift shims; generated Pods projects surgically updated (`.swift` source refs added, missing `.h/.m` refs and umbrella imports removed, aggregate `-l"swiftCompatibility56"` — pod install is unavailable offline from the CocoaPods CDN in this environment, a full online `pod install` supersedes the surgery) | Replaced    |
| Full iOS host build                                     | `pnpm check:native:ios` → **BUILD SUCCEEDED** + `verify-ios-build` OK (iOS 26.4 simulator runtime installed locally). Swift shims gained `LynxModule` witnesses (`name`/`methodLookup`/`init(param:)`/`init()`, selectors generated from spec headers) and iOS 12 deployment guards surfaced by the real build                                | Verified    |
| Screenshot parity (no golden existed)                   | `host-launch.png` golden captured; compare mode passes (0.63% differing pixels vs 2% budget)                                                                                                                                                                                                                                                  | Captured    |

No test was removed.

## Native integration — batch 15 (M8 Android Kotlin twins)

| Legacy coverage                             | Strata replacement                                                                                                                                                                                        | Disposition |
| ------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| No Android twin existed (M8 spec+core only) | Authored Kotlin shims for all 9 M8 modules (`@LynxNativeModule` names preserved), mirroring the Swift shims; every module now has native twins on both platforms                                          | Added       |
| Twin verification                           | `pnpm check:native:android` BUILD SUCCESSFUL (compiles every module's Android sources, incl. the 9 new Kotlin twins). Host app registration (apps/go placeholders, iOS autolink/Pods) remains a follow-up | Verified    |

No test was removed.

## Native integration — M8 iOS registration (pod install)

| Legacy coverage                                             | Strata replacement                                                                                                                                                                                                                                                                                                                    | Disposition |
| ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Registry generated from ObjC `@LynxNativeModule` interfaces | Swift shims carry explicit autolink scanner markers (`@LynxNativeModule("X") @interface X` comments — the 4.2.0 plugin scanner is text-based and ObjC-shaped); M8 packages linked into the playground workspace; fresh `pod install` registers **75/75** modules and generates pristine Pods projects (superseding the local surgery) | Registered  |
| Full iOS build on generated projects                        | `pnpm check:native:ios` BUILD SUCCEEDED on plugin-generated projects; screenshot parity still passes (0.72%)                                                                                                                                                                                                                          | Verified    |
| Android host registration for M8                            | No Lynx host app exists yet on Android (apps/go is a generated skeleton with empty dependencies by design); twins compile-verified by `check:native:android`. Full Go host wiring remains separate generator work                                                                                                                     | Deferred    |

No test was removed.

## M7 — Strata Go full Android host

| Legacy coverage                                             | Strata replacement                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | Disposition |
| ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------- |
| apps/go Android skeleton (empty module dirs, stub activity) | Generator emits per-module library builds (sourceSets → package android trees), app deps on all 75 modules, a scanned `StrataModuleRegistry` (75 registrations), `StrataGoApplication` (LynxEnv init + HTTP template provider + `BuiltInBehavior`), INTERNET + launcher activity in the manifest, and a `LynxView` MainActivity loading the dev-server bundle. Verified: `:app:assembleDebug` BUILD SUCCESSFUL; on the API 36 emulator the app installs, launches, fetches the bundle (164410 bytes), and renders the showcase DOM (75/348 header from live JS). Custom `lynxpo-*` view behaviors are not yet registered in the Go host (cards render frames only) | Completed   |
| splash-screen Android twin stray outside src/main/java      | Replaced with a spec-conforming annotated Kotlin twin under `src/main/java` (the stray file compiled in no gate)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | Fixed       |

No test was removed.

## M7 — Strata Go host completion (view behaviors + iOS host)

| Legacy coverage                                      | Strata replacement                                                                                                                                                                                                                                                                                                                                                                                                                                   | Disposition   |
| ---------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------- |
| Go Android host missing `lynxpo-*` element behaviors | Generator scans Class-C view IRs + Kotlin templates and emits `StrataViewBehaviors` (Behavior + LynxUI wrappers, `@LynxProp` conversions) for all 13 elements, registered in MainActivity; app sourceSets include the template dirs. Emulator-verified: gradient/blur/dom/symbols/checkbox/mesh/glass/button all render content                                                                                                                      | Completed     |
| Go iOS host was an SPM-only shell                    | Generator transforms the playground LynxpoHost template (Podfile, xcodeproj, workspace, app sources incl. 13 lazy-registered UI classes) into `apps/go/ios` (StrataGo*, com.strata.go), copies binary assets (bundle, sample.mp4, xcassets), and emits `apps/go/package.json` linking all 75 `@strata/*` deps for autolink discovery. Verified: `pod install` (75 registered) + `xcodebuild` BUILD SUCCEEDED + simulator launch renders the showcase | Completed     |
| CI on feat/strata                                    | CI triggers on `main` pushes + PRs only (by workflow design); main has been red since 2026-11-24 on a legacy biome error in `packages/modules/image` (pre-migration code). Opening the feat/strata PR runs the full suite against this tree                                                                                                                                                                                                          | Deferred (PR) |

No test was removed.

## Tooling migration — Biome → oxlint/oxfmt

| Legacy coverage                                | Strata replacement                                                                                                                                                                                        | Disposition |
| ---------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Biome 2.6.8 (lint + format + organize imports) | oxlint 1.97.0 (`pnpm lint`, per-package `check` scripts) + oxfmt 0.82.0 (`pnpm format`/`format:check`); configs mirror the Biome ruleset incl. generated-path exclusions; one-time oxfmt sweep (93 files) | Migrated    |

No test was removed.

## M7 — Nitro tranche: all 75 modules in the RN host

| Legacy coverage                                         | Strata replacement                                                                                                                                                                                                                                                                                                                                                                                                                                                   | Disposition |
| ------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| Nitro host was a 2-module spike (haptics, secure-store) | `scripts/gen-nitro-packages.mjs` scaffolds `packages/strata-nitro-<m>` for the other 73: nitrogen specs from codegen, hybrid Swift/Kotlin delegating to transplanted Lynx twin bodies (Lynx conformance/witnesses, `JavaOnly*`, `Callback`, `sendGlobalEvent` neutralized), conversions via generated-spec parsing. Codegen drops `Promise` for `Record[]` returns (nitrogen 0.37.2 bridge bug; goldens regenerated). RN host shows a generated 75-module probe list | Completed   |
| Verification                                            | iOS: Release BUILD SUCCEEDED (163 pods), simulator shows the 75-module list, boot:true. Android: `:app:assembleRelease` BUILD SUCCESSFUL (40.8 MB APK); emulator shows the list and a live probe (`appearance → "light"`)                                                                                                                                                                                                                                            | Verified    |

No test was removed.
