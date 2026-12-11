//! M1 baseline bench harness (T1.7).
//!
//! Measures the cost of the Rust core and the C-ABI boundary:
//! - `empty_call`: one no-op FFI call (`strata_buffer_free` of an empty buffer),
//! - `string_1kb`: FFI seal + free of a 1 KiB string payload,
//! - `buffer_1mb`: FFI seal + free of a 1 MiB buffer,
//! - `*_open`: FFI open + free on a prebuilt envelope,
//! - `core_*`: the same seal directly in Rust (no boundary).
//!
//! `main_hop` is the static count of main-thread dispatches in generated
//! `@thread js` implementations, supplied by `apps/bench` via `--main-hop`.
//! Without that flag it is emitted as `null`, never faked. Emit the full
//! baseline with `pnpm bench:baseline` (or `--out bench/baseline.json`).

use std::hint::black_box;
use std::process::ExitCode;
use std::time::Instant;

use strata_ffi::StrataBuffer;
use strata_m_secure_store::ffi::{
    strata_secure_store_buffer_free, strata_secure_store_open, strata_secure_store_seal,
    strata_secure_store_self_test,
};
use strata_m_secure_store::{KEY_LEN, seal};

const KEY: [u8; KEY_LEN] = [7_u8; KEY_LEN];
const AAD: &[u8] = b"bench-item";

fn measure(iterations: u64, mut operation: impl FnMut()) -> f64 {
    for _ in 0..(iterations / 10).max(1) {
        operation();
    }
    let start = Instant::now();
    for _ in 0..iterations {
        operation();
    }
    start.elapsed().as_nanos() as f64 / iterations as f64
}

fn seal_wire(plaintext: &[u8]) -> Option<Vec<u8>> {
    let mut out = StrataBuffer::empty();
    // SAFETY: all pointers are valid for their stated lengths; `out` is owned.
    let status = unsafe {
        strata_secure_store_seal(
            KEY.as_ptr(),
            KEY.len(),
            plaintext.as_ptr(),
            plaintext.len(),
            AAD.as_ptr(),
            AAD.len(),
            &mut out,
        )
    };
    if status != 0 {
        return None;
    }
    // SAFETY: `out` was just produced by `from_vec` and is freed once.
    let wire = unsafe { out.into_vec() };
    Some(wire)
}

fn bench_ffi(plaintext: &[u8], iterations: u64) -> Option<(f64, f64)> {
    let wire = seal_wire(plaintext)?;
    let seal_ns = measure(iterations, || {
        let mut out = StrataBuffer::empty();
        // SAFETY: pointers are valid; the output is freed below.
        let status = unsafe {
            strata_secure_store_seal(
                KEY.as_ptr(),
                KEY.len(),
                plaintext.as_ptr(),
                plaintext.len(),
                AAD.as_ptr(),
                AAD.len(),
                &mut out,
            )
        };
        black_box(status);
        // SAFETY: `out` is an owned buffer, freed exactly once.
        unsafe { strata_secure_store_buffer_free(out) };
    });
    let open_ns = measure(iterations, || {
        let mut out = StrataBuffer::empty();
        // SAFETY: `wire` is a valid envelope; the output is freed below.
        let status = unsafe {
            strata_secure_store_open(
                KEY.as_ptr(),
                KEY.len(),
                wire.as_ptr(),
                wire.len(),
                AAD.as_ptr(),
                AAD.len(),
                &mut out,
            )
        };
        black_box(status);
        // SAFETY: `out` is an owned buffer, freed exactly once.
        unsafe { strata_secure_store_buffer_free(out) };
    });
    Some((seal_ns, open_ns))
}

fn bench_core(plaintext: &[u8], iterations: u64) -> f64 {
    measure(iterations, || {
        let _ = black_box(seal(&KEY, plaintext, AAD));
    })
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut out_path: Option<String> = None;
    let mut main_hop: Option<u64> = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out_path = args.next(),
            "--main-hop" => {
                let Some(raw) = args.next() else {
                    eprintln!("strata-bench: --main-hop requires a value");
                    return ExitCode::FAILURE;
                };
                match raw.parse::<u64>() {
                    Ok(value) => main_hop = Some(value),
                    Err(_) => {
                        eprintln!("strata-bench: invalid --main-hop value `{raw}`");
                        return ExitCode::FAILURE;
                    }
                }
            }
            other => {
                eprintln!("strata-bench: unexpected argument `{other}`");
                return ExitCode::FAILURE;
            }
        }
    }
    let (main_hop_value, main_hop_kind) = match main_hop {
        Some(value) => (value.to_string(), "static-scan"),
        None => ("null".to_owned(), "unmeasured"),
    };

    let string_1kb = vec![b's'; 1024];
    let buffer_1mb = vec![0xAB_u8; 1024 * 1024];

    let empty_ns = measure(100_000, || {
        // SAFETY: freeing an empty buffer is a no-op; `black_box` keeps the call.
        unsafe { strata_secure_store_buffer_free(black_box(StrataBuffer::empty())) };
    });
    let self_test_ns = measure(10_000, || {
        black_box(strata_secure_store_self_test());
    });

    let Some((string_seal, string_open)) = bench_ffi(&string_1kb, 10_000) else {
        eprintln!("strata-bench: seal failed for 1 KiB payload");
        return ExitCode::FAILURE;
    };
    let Some((buffer_seal, buffer_open)) = bench_ffi(&buffer_1mb, 200) else {
        eprintln!("strata-bench: seal failed for 1 MiB payload");
        return ExitCode::FAILURE;
    };
    let core_1kb = bench_core(&string_1kb, 10_000);
    let core_1mb = bench_core(&buffer_1mb, 200);

    let json = format!(
        concat!(
            "{{\n",
            "  \"schema\": 1,\n",
            "  \"engine\": \"native-rust\",\n",
            "  \"os\": \"{os}\",\n",
            "  \"arch\": \"{arch}\",\n",
            "  \"metrics\": {{\n",
            "    \"empty_call\": {{ \"unit\": \"ns/op\", \"value\": {empty:.1} }},\n",
            "    \"ffi_self_test\": {{ \"unit\": \"ns/op\", \"value\": {self_test:.1} }},\n",
            "    \"string_1kb_seal\": {{ \"unit\": \"ns/op\", \"value\": {ss:.1} }},\n",
            "    \"string_1kb_open\": {{ \"unit\": \"ns/op\", \"value\": {so:.1} }},\n",
            "    \"buffer_1mb_seal\": {{ \"unit\": \"ns/op\", \"value\": {bs:.1} }},\n",
            "    \"buffer_1mb_open\": {{ \"unit\": \"ns/op\", \"value\": {bo:.1} }},\n",
            "    \"core_string_1kb_seal\": {{ \"unit\": \"ns/op\", \"value\": {c1:.1} }},\n",
            "    \"core_buffer_1mb_seal\": {{ \"unit\": \"ns/op\", \"value\": {c2:.1} }},\n",
            "    \"main_hop\": {{ \"unit\": \"hops\", \"value\": {mh}, \"kind\": \"{mhk}\" }}\n",
            "  }}\n",
            "}}\n"
        ),
        os = std::env::consts::OS,
        arch = std::env::consts::ARCH,
        empty = empty_ns,
        self_test = self_test_ns,
        ss = string_seal,
        so = string_open,
        bs = buffer_seal,
        bo = buffer_open,
        c1 = core_1kb,
        c2 = core_1mb,
        mh = main_hop_value,
        mhk = main_hop_kind,
    );

    if let Some(path) = out_path {
        if let Err(error) = std::fs::write(&path, &json) {
            eprintln!("strata-bench: cannot write {path}: {error}");
            return ExitCode::FAILURE;
        }
        println!("wrote {path}");
    } else {
        print!("{json}");
    }
    ExitCode::SUCCESS
}
