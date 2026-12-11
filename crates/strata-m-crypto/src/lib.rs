//! `strata-m-crypto` — the portable core for the `crypto` module.
//!
//! The core owns digest and randomness semantics (RustCrypto digests, OS
//! randomness via `rand`'s `OsRng`); native shims only forward calls.
//!
//! The module spec (`spec/crypto.spec.ts`) maps:
//! - `getRandomBytes(byteCount)` → [`random_bytes_base64`],
//! - `randomUUID()` → [`random_uuid_v4`],
//! - `digestString(algorithm, data, encoding)` → [`digest_string`],
//! - the `*Async` variants reuse the same functions behind a promise.
//!
//! Legacy contract preserved: unsupported algorithms and byte counts
//! outside `1..=1024` are errors (the JS bridge surfaces them as `null`),
//! and any encoding other than `BASE64` defaults to hex.
//!
//! No panics: every failure is a typed [`Error`].

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use base64::{Engine as _, engine::general_purpose::STANDARD};
use rand::RngCore as _;

/// Largest byte count the legacy surface accepts.
pub const MAX_RANDOM_BYTES: usize = 1024;

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// The digest algorithm is not one of MD5/SHA1/SHA256/SHA384/SHA512.
    UnsupportedAlgorithm(String),
    /// The requested random byte count is outside `1..=1024`.
    InvalidByteCount(f64),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnsupportedAlgorithm(algorithm) => {
                write!(f, "crypto: unsupported digest algorithm: {algorithm}")
            }
            Self::InvalidByteCount(count) => {
                write!(f, "crypto: byte count out of range 1..=1024: {count}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// A digest algorithm supported by the legacy surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    Md5,
    Sha1,
    Sha256,
    Sha384,
    Sha512,
}

impl Algorithm {
    /// Parse an Expo-style name (`SHA256`), case-insensitively; the
    /// hyphenated JCA spelling (`SHA-256`) is accepted too.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name.to_ascii_uppercase().replace('-', "").as_str() {
            "MD5" => Some(Self::Md5),
            "SHA1" => Some(Self::Sha1),
            "SHA256" => Some(Self::Sha256),
            "SHA384" => Some(Self::Sha384),
            "SHA512" => Some(Self::Sha512),
            _ => None,
        }
    }
}

/// Output encoding for [`digest_string`]. Anything but `BASE64` is hex,
/// matching the legacy default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Hex,
    Base64,
}

impl Encoding {
    #[must_use]
    pub fn parse(name: &str) -> Self {
        if name.eq_ignore_ascii_case("BASE64") {
            Self::Base64
        } else {
            Self::Hex
        }
    }
}

/// Digest `data` with `algorithm`.
///
/// # Errors
/// Returns [`Error::UnsupportedAlgorithm`] for unknown names.
pub fn digest(algorithm: &str, data: &[u8]) -> Result<Vec<u8>, Error> {
    let algorithm = Algorithm::parse(algorithm)
        .ok_or_else(|| Error::UnsupportedAlgorithm(algorithm.to_string()))?;
    use md5::Digest as _;
    Ok(match algorithm {
        Algorithm::Md5 => md5::Md5::digest(data).to_vec(),
        Algorithm::Sha1 => sha1::Sha1::digest(data).to_vec(),
        Algorithm::Sha256 => sha2::Sha256::digest(data).to_vec(),
        Algorithm::Sha384 => sha2::Sha384::digest(data).to_vec(),
        Algorithm::Sha512 => sha2::Sha512::digest(data).to_vec(),
    })
}

/// Digest `data` and encode the result. The data is hashed as UTF-8,
/// exactly like both legacy twins.
///
/// # Errors
/// Returns [`Error::UnsupportedAlgorithm`] for unknown algorithm names.
pub fn digest_string(algorithm: &str, data: &str, encoding: &str) -> Result<String, Error> {
    let raw = digest(algorithm, data.as_bytes())?;
    Ok(match Encoding::parse(encoding) {
        Encoding::Hex => hex(&raw),
        Encoding::Base64 => STANDARD.encode(raw),
    })
}

/// Fill `count` bytes from the OS random source (base64 is applied by the
/// caller-facing [`random_bytes_base64`]).
///
/// # Errors
/// Returns [`Error::InvalidByteCount`] when `byte_count` truncates outside
/// `1..=1024` (the JS bridge passes a `double`; the legacy twins truncate
/// toward zero first).
pub fn random_bytes(byte_count: f64) -> Result<Vec<u8>, Error> {
    let count = byte_count as usize;
    if count == 0 || count > MAX_RANDOM_BYTES {
        return Err(Error::InvalidByteCount(byte_count));
    }
    let mut bytes = vec![0_u8; count];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    Ok(bytes)
}

/// [`random_bytes`] encoded as standard base64 — the legacy return shape.
///
/// # Errors
/// Returns [`Error::InvalidByteCount`] outside `1..=1024`.
pub fn random_bytes_base64(byte_count: f64) -> Result<String, Error> {
    Ok(STANDARD.encode(random_bytes(byte_count)?))
}

/// A random RFC 4122 version-4 UUID, lowercase (the
/// Android `UUID.randomUUID()` shape). Infallible: `rand`'s `OsRng`
/// has no fallible path.
#[must_use]
pub fn random_uuid_v4() -> String {
    let mut bytes = [0_u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex = hex(&bytes);
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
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
    fn known_answer_vectors_hex() {
        assert_eq!(
            digest_string("MD5", "abc", "HEX").unwrap(),
            "900150983cd24fb0d6963f7d28e17f72"
        );
        assert_eq!(
            digest_string("SHA1", "abc", "HEX").unwrap(),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            digest_string("SHA256", "abc", "HEX").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            digest_string("SHA384", "abc", "HEX").unwrap(),
            "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7"
        );
        assert_eq!(
            digest_string("SHA512", "abc", "HEX").unwrap(),
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
    }

    #[test]
    fn known_answer_base64_and_case_insensitive_names() {
        assert_eq!(
            digest_string("sha256", "abc", "BASE64").unwrap(),
            "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0="
        );
        assert_eq!(
            digest_string("SHA-256", "abc", "base64").unwrap(),
            "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0="
        );
    }

    #[test]
    fn encoding_defaults_to_hex_and_unknown_algorithm_is_typed() {
        assert_eq!(
            digest_string("SHA256", "abc", "nope").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(matches!(
            digest_string("SHA999", "abc", "HEX"),
            Err(Error::UnsupportedAlgorithm(_))
        ));
    }

    #[test]
    fn random_bytes_bounds_and_shape() {
        assert_eq!(random_bytes(16.0).unwrap().len(), 16);
        assert_eq!(random_bytes_base64(16.0).unwrap().len(), 24);
        // JS doubles truncate toward zero in the legacy twins.
        assert_eq!(random_bytes(16.9).unwrap().len(), 16);
        assert!(matches!(random_bytes(0.0), Err(Error::InvalidByteCount(_))));
        assert!(matches!(
            random_bytes(1025.0),
            Err(Error::InvalidByteCount(_))
        ));
        assert!(matches!(
            random_bytes(f64::NAN),
            Err(Error::InvalidByteCount(_))
        ));
        assert_eq!(random_bytes(1024.0).unwrap().len(), 1024);
    }

    #[test]
    fn uuid_v4_shape() {
        let uuid = random_uuid_v4();
        let bytes = uuid.as_bytes();
        assert_eq!(uuid.len(), 36);
        for index in [8, 13, 18, 23] {
            assert_eq!(bytes[index], b'-');
        }
        assert_eq!(bytes[14], b'4');
        assert!(matches!(bytes[19], b'8' | b'9' | b'a' | b'b'));
        assert!(bytes.iter().all(|byte| {
            *byte == b'-' || byte.is_ascii_digit() || (b'a'..=b'f').contains(byte)
        }));
        assert_ne!(random_uuid_v4(), random_uuid_v4());
    }
}
