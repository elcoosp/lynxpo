//! `strata-m-secure-store` — the portable core for the `secure-store` module.
//!
//! Key custody is an OS concern (Keychain on iOS, Keystore on Android) and lives
//! in the generated shims. This crate owns only the portable cryptographic
//! envelope: AES-256-GCM with a random 96-bit nonce and caller-supplied AAD.
//!
//! The module spec (`spec/secure-store.spec.ts`) maps:
//! - `setItem(key, value)` → `seal` in the shim, persist `Envelope`,
//! - `getItem(key)` → load `Envelope` in the shim, `open` here,
//! - `deleteItem(key)` / `isAvailable()` → shim-only.
//!
//! No panics: every failure is a typed [`Error`].

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod ffi;
#[cfg(target_os = "android")]
pub mod jni_bridge;

use aes_gcm::aead::Aead;
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};

/// Required AES-256 key length in bytes.
pub const KEY_LEN: usize = 32;
/// GCM nonce length in bytes (96-bit, per NIST SP 800-38D).
pub const NONCE_LEN: usize = 12;

/// A sealed value: nonce + ciphertext (which includes the GCM tag).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub nonce: [u8; NONCE_LEN],
    pub ciphertext: Vec<u8>,
}

/// Typed failures. Never panics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The cipher rejected the plaintext (e.g. too large for the buffer).
    Encrypt,
    /// Authentication failed: wrong key, tampered ciphertext, or wrong AAD.
    Decrypt,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Encrypt => f.write_str("secure-store: encryption failed"),
            Self::Decrypt => f.write_str("secure-store: authentication failed"),
        }
    }
}

impl std::error::Error for Error {}

fn cipher(key: &[u8; KEY_LEN]) -> Aes256Gcm {
    Aes256Gcm::new(key.into())
}

/// Encrypt `plaintext` under `key` with a fresh random nonce.
///
/// # Errors
/// Returns [`Error::Encrypt`] if the cipher cannot seal the input.
pub fn seal(key: &[u8; KEY_LEN], plaintext: &[u8], aad: &[u8]) -> Result<Envelope, Error> {
    let cipher = cipher(key);
    let mut nonce_bytes = [0_u8; NONCE_LEN];
    getrandom::fill(&mut nonce_bytes).map_err(|_| Error::Encrypt)?;
    let nonce = Nonce::from(nonce_bytes);
    let ciphertext = cipher
        .encrypt(
            &nonce,
            aes_gcm::aead::Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|_| Error::Encrypt)?;
    let mut out = [0_u8; NONCE_LEN];
    out.copy_from_slice(&nonce);
    Ok(Envelope {
        nonce: out,
        ciphertext,
    })
}

/// Decrypt an [`Envelope`]. `aad` must match the value used by [`seal`].
///
/// # Errors
/// Returns [`Error::Decrypt`] on any authentication failure.
pub fn open(key: &[u8; KEY_LEN], envelope: &Envelope, aad: &[u8]) -> Result<Vec<u8>, Error> {
    let cipher = cipher(key);
    let nonce = Nonce::from(envelope.nonce);
    cipher
        .decrypt(
            &nonce,
            aes_gcm::aead::Payload {
                msg: &envelope.ciphertext,
                aad,
            },
        )
        .map_err(|_| Error::Decrypt)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> [u8; KEY_LEN] {
        [7_u8; KEY_LEN]
    }

    #[test]
    fn round_trips() {
        let envelope = seal(&key(), b"hello strata", b"item-1").unwrap();
        let plaintext = open(&key(), &envelope, b"item-1").unwrap();
        assert_eq!(plaintext, b"hello strata");
    }

    #[test]
    fn nonces_are_random() {
        let a = seal(&key(), b"x", b"").unwrap();
        let b = seal(&key(), b"x", b"").unwrap();
        assert_ne!(a.nonce, b.nonce);
        assert_ne!(a.ciphertext, b.ciphertext);
    }

    #[test]
    fn rejects_wrong_key() {
        let envelope = seal(&key(), b"secret", b"").unwrap();
        assert_eq!(open(&[8_u8; KEY_LEN], &envelope, b""), Err(Error::Decrypt));
    }

    #[test]
    fn rejects_tampered_ciphertext() {
        let mut envelope = seal(&key(), b"secret", b"").unwrap();
        envelope.ciphertext[0] ^= 0xFF;
        assert_eq!(open(&key(), &envelope, b""), Err(Error::Decrypt));
    }

    #[test]
    fn rejects_aad_mismatch() {
        let envelope = seal(&key(), b"secret", b"item-1").unwrap();
        assert_eq!(open(&key(), &envelope, b"item-2"), Err(Error::Decrypt));
    }
}
