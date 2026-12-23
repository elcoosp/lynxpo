//! JNI bridge for the secure-store core (Android).
//!
//! Java's `com.strata.securestore.SecureStoreBridge` declares the matching
//! `native` methods. Byte arrays are used at the boundary so the shim owns
//! string encoding and the Rust side stays UTF-8 agnostic.

#![cfg(target_os = "android")]

use jni::objects::{JByteArray, JClass};
use jni::sys::{JNI_FALSE, JNI_TRUE, jboolean, jbyteArray};
use jni::{Env, EnvUnowned, Outcome};
use strata_ffi::{StrataError, StrataStatus, guard};

use crate::{KEY_LEN, KEY_LEN as KEY, NONCE_LEN, open, seal};

fn failure(message: impl Into<String>) -> StrataError {
    StrataError::new(StrataStatus::Failure, message)
}

fn invalid(message: impl Into<String>) -> StrataError {
    StrataError::new(StrataStatus::InvalidArgument, message)
}

fn read(env: &mut Env<'_>, array: &JByteArray, what: &str) -> Result<Vec<u8>, StrataError> {
    env.convert_byte_array(array)
        .map_err(|error| invalid(format!("{what}: {error}")))
}

fn key_from(bytes: &[u8]) -> Result<[u8; KEY_LEN], StrataError> {
    if bytes.len() != KEY_LEN {
        return Err(invalid("key must be exactly 32 bytes"));
    }
    let mut key = [0_u8; KEY];
    key.copy_from_slice(bytes);
    Ok(key)
}

fn seal_wire(
    env: &mut Env<'_>,
    key: JByteArray,
    plaintext: JByteArray,
    aad: JByteArray,
) -> Result<Vec<u8>, StrataError> {
    let key = key_from(&read(env, &key, "key")?)?;
    let plaintext = read(env, &plaintext, "plaintext")?;
    let aad = read(env, &aad, "aad")?;
    let envelope = seal(&key, &plaintext, &aad).map_err(|_| failure("encryption failed"))?;
    let mut wire = Vec::with_capacity(NONCE_LEN + envelope.ciphertext.len());
    wire.extend_from_slice(&envelope.nonce);
    wire.extend_from_slice(&envelope.ciphertext);
    Ok(wire)
}

fn open_wire(
    env: &mut Env<'_>,
    key: JByteArray,
    wire: JByteArray,
    aad: JByteArray,
) -> Result<Vec<u8>, StrataError> {
    let key = key_from(&read(env, &key, "key")?)?;
    let wire = read(env, &wire, "envelope")?;
    let aad = read(env, &aad, "aad")?;
    if wire.len() < NONCE_LEN {
        return Err(invalid("envelope is shorter than a nonce"));
    }
    let mut nonce = [0_u8; NONCE_LEN];
    nonce.copy_from_slice(&wire[..NONCE_LEN]);
    let envelope = crate::Envelope {
        nonce,
        ciphertext: wire[NONCE_LEN..].to_vec(),
    };
    open(&key, &envelope, &aad).map_err(|_| failure("authentication failed"))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_strata_securestore_SecureStoreBridge_seal<'caller>(
    mut env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    key: JByteArray<'caller>,
    plaintext: JByteArray<'caller>,
    aad: JByteArray<'caller>,
) -> jbyteArray {
    let result = guard(|| {
        env.with_env_no_catch(|env| -> jni::errors::Result<jbyteArray> {
            let wire = match seal_wire(env, key, plaintext, aad) {
                Ok(wire) => wire,
                Err(_) => return Ok(std::ptr::null_mut()),
            };
            let array = env.byte_array_from_slice(&wire)?;
            Ok(array.into_raw())
        })
        .into_outcome()
    });
    match result {
        Ok(Outcome::Ok(array)) => array,
        Ok(Outcome::Err(_) | Outcome::Panic(_)) | Err(_) => std::ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_strata_securestore_SecureStoreBridge_open<'caller>(
    mut env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    key: JByteArray<'caller>,
    envelope: JByteArray<'caller>,
    aad: JByteArray<'caller>,
) -> jbyteArray {
    let result = guard(|| {
        env.with_env_no_catch(|env| -> jni::errors::Result<jbyteArray> {
            let plaintext = match open_wire(env, key, envelope, aad) {
                Ok(plaintext) => plaintext,
                Err(_) => return Ok(std::ptr::null_mut()),
            };
            let array = env.byte_array_from_slice(&plaintext)?;
            Ok(array.into_raw())
        })
        .into_outcome()
    });
    match result {
        Ok(Outcome::Ok(array)) => array,
        Ok(Outcome::Err(_) | Outcome::Panic(_)) | Err(_) => std::ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_strata_securestore_SecureStoreBridge_selfTest(
    _env: EnvUnowned<'_>,
    _class: JClass<'_>,
) -> jboolean {
    let result = guard(|| -> Result<bool, StrataError> {
        let key = [9_u8; KEY_LEN];
        let envelope = seal(&key, b"strata", b"self-test").map_err(|_| failure("seal failed"))?;
        let plaintext = open(&key, &envelope, b"self-test").map_err(|_| failure("open failed"))?;
        Ok(plaintext == b"strata")
    });
    match result {
        Ok(Ok(true)) => JNI_TRUE,
        _ => JNI_FALSE,
    }
}
