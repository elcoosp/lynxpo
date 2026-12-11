//! `strata-m-standard-web-crypto` — the portable core for the
//! `standard-web-crypto` module.
//!
//! The core owns WebCrypto algorithm-name resolution, hex encoding, and
//! the legacy string-length parsing for random bytes, over the shared
//! `strata-m-crypto` digests/randomness.
//!
//! The module spec (`spec/standard-web-crypto.spec.ts`) maps:
//! - `isAvailableAsync()` → [`is_available`],
//! - `randomBytesAsync(length)` → [`random_bytes_hex`],
//! - `digestAsync(algorithm, data)` → [`digest_hex`].
//!
//! Legacy contract preserved: algorithm names resolve by substring
//! (`SHA-1`/`SHA1`, `SHA-384`, `SHA-512`, `MD5`) with SHA-256 as the
//! default for anything else; unparsable or non-positive lengths yield
//! an empty string; empty data yields an empty string (the Android
//! twins' rule). One deliberate divergence: lengths are capped at 1024
//! bytes (the `@strata/crypto` bound) instead of the legacy unbounded
//! allocation.
//!
//! No panics: failures are typed [`Error`]s where the legacy surface
//! could fail at all.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use strata_m_crypto::Algorithm;

/// Largest random-byte count accepted (matches `@strata/crypto`).
pub const MAX_RANDOM_BYTES: i64 = 1024;

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// The requested length exceeds [`MAX_RANDOM_BYTES`].
    LengthTooLarge(i64),
    /// The shared crypto core rejected the operation.
    Crypto(String),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::LengthTooLarge(length) => {
                write!(f, "standard-web-crypto: length too large: {length}")
            }
            Self::Crypto(message) => write!(f, "standard-web-crypto: {message}"),
        }
    }
}

impl std::error::Error for Error {}

/// WebCrypto primitives are available wherever this core runs (both
/// legacy twins return `true` unconditionally).
#[must_use]
pub const fn is_available() -> bool {
    true
}

/// Resolve a WebCrypto algorithm name the legacy way: substring match on
/// the upper-cased name, SHA-256 by default.
#[must_use]
pub fn resolve_algorithm(name: &str) -> Algorithm {
    let upper = name.to_ascii_uppercase();
    if upper.contains("SHA-1") || upper == "SHA1" {
        Algorithm::Sha1
    } else if upper.contains("SHA-384") {
        Algorithm::Sha384
    } else if upper.contains("SHA-512") {
        Algorithm::Sha512
    } else if upper.contains("MD5") {
        Algorithm::Md5
    } else {
        Algorithm::Sha256
    }
}

/// Hex digest of `data` (UTF-8) under the resolved algorithm. Empty data
/// yields an empty string, matching the Android twins.
///
/// # Errors
/// [`Error::Crypto`] if the shared core rejects the digest.
pub fn digest_hex(algorithm: &str, data: &str) -> Result<String, Error> {
    if data.is_empty() {
        return Ok(String::new());
    }
    let resolved = resolve_algorithm(algorithm);
    let canonical = match resolved {
        Algorithm::Md5 => "MD5",
        Algorithm::Sha1 => "SHA1",
        Algorithm::Sha256 => "SHA256",
        Algorithm::Sha384 => "SHA384",
        Algorithm::Sha512 => "SHA512",
    };
    let raw = strata_m_crypto::digest(canonical, data.as_bytes())
        .map_err(|error| Error::Crypto(error.to_string()))?;
    Ok(hex(&raw))
}

/// Random bytes as lowercase hex for a legacy string `length`. The
/// string is trimmed and parsed as a strict decimal integer; unparsable
/// or non-positive values yield an empty string.
///
/// # Errors
/// [`Error::LengthTooLarge`] above [`MAX_RANDOM_BYTES`], or
/// [`Error::Crypto`] from the shared random source.
pub fn random_bytes_hex(length: &str) -> Result<String, Error> {
    let count: i64 = length.trim().parse().unwrap_or(0);
    if count <= 0 {
        return Ok(String::new());
    }
    if count > MAX_RANDOM_BYTES {
        return Err(Error::LengthTooLarge(count));
    }
    let bytes = strata_m_crypto::random_bytes(count as f64)
        .map_err(|error| Error::Crypto(error.to_string()))?;
    Ok(hex(&bytes))
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_is_unconditional() {
        assert!(is_available());
    }

    #[test]
    fn algorithm_resolution_matches_legacy() {
        assert_eq!(resolve_algorithm("SHA-256"), Algorithm::Sha256);
        assert_eq!(resolve_algorithm("SHA-1"), Algorithm::Sha1);
        assert_eq!(resolve_algorithm("SHA1"), Algorithm::Sha1);
        assert_eq!(resolve_algorithm("sha-384"), Algorithm::Sha384);
        assert_eq!(resolve_algorithm("SHA-512"), Algorithm::Sha512);
        assert_eq!(resolve_algorithm("MD5"), Algorithm::Md5);
        // Anything unrecognized falls back to SHA-256, like both twins.
        assert_eq!(resolve_algorithm("SHA-999"), Algorithm::Sha256);
        assert_eq!(resolve_algorithm(""), Algorithm::Sha256);
    }

    #[test]
    fn digest_known_answers() {
        assert_eq!(
            digest_hex("SHA-256", "hello").unwrap(),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        assert_eq!(
            digest_hex("SHA-1", "abc").unwrap(),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            digest_hex("nonsense", "abc").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn empty_data_yields_empty_string() {
        assert_eq!(digest_hex("SHA-256", "").unwrap(), "");
    }

    #[test]
    fn random_hex_length_parsing() {
        assert_eq!(random_bytes_hex("16").unwrap().len(), 32);
        assert_eq!(random_bytes_hex(" 16 ").unwrap().len(), 32);
        assert_eq!(random_bytes_hex("abc").unwrap(), "");
        assert_eq!(random_bytes_hex("0").unwrap(), "");
        assert_eq!(random_bytes_hex("-3").unwrap(), "");
        assert_eq!(random_bytes_hex("16.5").unwrap(), "");
        let hex16 = random_bytes_hex("16").unwrap();
        assert!(
            hex16
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
        );
        assert!(matches!(
            random_bytes_hex("1025"),
            Err(Error::LengthTooLarge(1025))
        ));
        assert_eq!(random_bytes_hex("1024").unwrap().len(), 2048);
    }
}
