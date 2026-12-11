## Addendum: Swift shim replaces legacy ObjC twin

Authored Swift shim (`ios/src/<Module>.swift`, `@objc` registration
name preserved) porting the legacy stub behavior 1:1; legacy
`.h/.m` deleted. Verified with `swiftc -typecheck` against a
protocol mirror of the generated header. Android twins already
matched the generated specs and were unchanged.
