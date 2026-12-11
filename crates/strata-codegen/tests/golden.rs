use std::path::{Path, PathBuf};

use strata_codegen::{compile, emit};

fn golden(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name)
}

fn check(name: &str, spec: &str) {
    let spec = compile(spec).unwrap_or_else(|_| panic!("{name} spec must compile"));
    let emitted = emit(&spec);

    for (relative, expected) in &emitted.files {
        let path = golden(name).join(relative);
        let actual = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert_eq!(&actual, expected, "drifted {}", path.display());
    }

    let second = emit(&spec);
    assert_eq!(
        emitted.files, second.files,
        "{name} emitter is not idempotent"
    );
}

#[test]
fn haptics_matches_golden_files() {
    check(
        "haptics",
        include_str!("../../../packages/modules/haptics/spec/haptics.spec.ts"),
    );
}

#[test]
fn secure_store_matches_golden_files() {
    check(
        "secure-store",
        include_str!("../../../packages/modules/secure-store/spec/secure-store.spec.ts"),
    );
}
