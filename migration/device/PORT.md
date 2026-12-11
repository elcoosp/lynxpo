## Addendum: Swift shim replaces legacy ObjC twin

The legacy ObjC twin was replaced by an authored Swift shim
(`ios/src/<Module>.swift`, `@objc(<Module>)` registration name,
generated-spec conforming) implementing the same logic 1:1
(device: utsname/build info; network: getifaddrs + reachability;
cellular: honest unknown values without CoreTelephony; constants:
environment values). Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs (device was already Kotlin) and were
left unchanged; aggregate `check:native:android` stays green.
