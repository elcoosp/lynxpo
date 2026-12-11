## Addendum: native-integration pilot (Swift/Kotlin shims)

Legacy ObjC/Java twins replaced by authored shims implementing the
generated specs directly: `ios/src/BatteryModule.swift`
(`@objc(BatteryModule)`, protocol-conforming) and
`android/.../BatteryModule.kt` (same FQN/package as the Java twin).
Verified: Swift typechecks against a protocol mirror of the generated
header; `pnpm check:native:android` green with the Kotlin twin.
iOS adds the previously-missing `isBatteryOptimizationEnabled`
(`false` — no iOS equivalent). Remaining 74 modules follow this
pattern in the integration tranche (per-module: delete legacy
twin files, add Swift/Kotlin shims, re-verify both builds).
