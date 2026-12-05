//! C-ABI boundary for the secure-store core.
//!
//! The generated ObjC (iOS) and Java/JNI (Android) shims call these functions.
//! Every entry point runs inside [`strata_ffi::guard`], so no panic crosses the
//! boundary; failures are stable [`StrataStatus`] codes.
//!
//! Envelope wire format: `nonce (12 bytes) || ciphertext+tag`.

use strata_ffi::{StrataBuffer, StrataError, StrataStatus, guard};

use crate::{Envelope, KEY_LEN, NONCE_LEN, open, seal};

fn invalid(message: &str) -> StrataError {
    StrataError::new(StrataStatus::InvalidArgument, message)
}

/// # Safety
/// When `len > 0`, `ptr` must point to `len` readable bytes for the duration of
/// the call.
unsafe fn as_slice<'a>(ptr: *const u8, len: usize) -> Result<&'a [u8], StrataError> {
    if len == 0 {
        return Ok(&[]);
    }
    if ptr.is_null() {
        return Err(invalid("null pointer with non-zero length"));
    }
    // SAFETY: upheld by the caller contract; the borrow ends before return.
    Ok(unsafe { std::slice::from_raw_parts(ptr, len) })
}

fn status(result: Result<Result<(), StrataError>, StrataError>) -> i32 {
    match result {
        Ok(Ok(())) => StrataStatus::Ok.code(),
        Ok(Err(error)) | Err(error) => error.status().code(),
    }
}

/// Seal `plaintext` under a 32-byte `key` with `aad`, writing
/// `nonce || ciphertext` into `out` (free it with [`strata_ffi::strata_buffer_free`]).
///
/// # Safety
/// All non-null pointers must be valid for their stated lengths; `out` must be
/// writable and not alias the input buffers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strata_secure_store_seal(
    key: *const u8,
    key_len: usize,
    plaintext: *const u8,
    plaintext_len: usize,
    aad: *const u8,
    aad_len: usize,
    out: *mut StrataBuffer,
) -> i32 {
    status(guard(|| {
        if out.is_null() {
            return Err(invalid("out buffer is null"));
        }
        if key_len != KEY_LEN {
            return Err(invalid("key must be exactly 32 bytes"));
        }
        // SAFETY: caller contract; key_len is checked to be 32.
        let key_bytes = unsafe { as_slice(key, key_len)? };
        let mut key_array = [0_u8; KEY_LEN];
        key_array.copy_from_slice(key_bytes);
        // SAFETY: caller contract.
        let plaintext = unsafe { as_slice(plaintext, plaintext_len)? };
        // SAFETY: caller contract.
        let aad = unsafe { as_slice(aad, aad_len)? };

        let envelope = seal(&key_array, plaintext, aad)
            .map_err(|_| StrataError::new(StrataStatus::Failure, "encryption failed"))?;
        let mut wire = Vec::with_capacity(NONCE_LEN + envelope.ciphertext.len());
        wire.extend_from_slice(&envelope.nonce);
        wire.extend_from_slice(&envelope.ciphertext);
        // SAFETY: out is checked non-null and caller guarantees it is writable.
        unsafe { out.write(StrataBuffer::from_vec(wire)) };
        Ok(())
    }))
}

/// Open an envelope produced by [`strata_secure_store_seal`], writing the
/// plaintext into `out` (free it with [`strata_ffi::strata_buffer_free`]).
///
/// # Safety
/// All non-null pointers must be valid for their stated lengths; `out` must be
/// writable and not alias the input buffers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strata_secure_store_open(
    key: *const u8,
    key_len: usize,
    envelope: *const u8,
    envelope_len: usize,
    aad: *const u8,
    aad_len: usize,
    out: *mut StrataBuffer,
) -> i32 {
    status(guard(|| {
        if out.is_null() {
            return Err(invalid("out buffer is null"));
        }
        if key_len != KEY_LEN {
            return Err(invalid("key must be exactly 32 bytes"));
        }
        // SAFETY: caller contract; key_len is checked to be 32.
        let key_bytes = unsafe { as_slice(key, key_len)? };
        let mut key_array = [0_u8; KEY_LEN];
        key_array.copy_from_slice(key_bytes);
        // SAFETY: caller contract.
        let wire = unsafe { as_slice(envelope, envelope_len)? };
        // SAFETY: caller contract.
        let aad = unsafe { as_slice(aad, aad_len)? };

        if wire.len() < NONCE_LEN {
            return Err(invalid("envelope is shorter than a nonce"));
        }
        let mut nonce = [0_u8; NONCE_LEN];
        nonce.copy_from_slice(&wire[..NONCE_LEN]);
        let envelope = Envelope {
            nonce,
            ciphertext: wire[NONCE_LEN..].to_vec(),
        };

        let plaintext = open(&key_array, &envelope, aad)
            .map_err(|_| StrataError::new(StrataStatus::Failure, "authentication failed"))?;
        // SAFETY: out is checked non-null and caller guarantees it is writable.
        unsafe { out.write(StrataBuffer::from_vec(plaintext)) };
        Ok(())
    }))
}

/// Free a buffer returned by [`strata_secure_store_seal`] or
/// [`strata_secure_store_open`].
///
/// # Safety
/// `buffer` must be null or an owned allocation produced by this crate and not
/// freed already.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strata_secure_store_buffer_free(buffer: StrataBuffer) {
    // SAFETY: upheld by the caller contract.
    unsafe { strata_ffi::strata_buffer_free(buffer) };
}

/// Smoke-test the boundary without passing buffers.
#[unsafe(no_mangle)]
pub extern "C" fn strata_secure_store_self_test() -> i32 {
    status(guard(|| {
        let key = [9_u8; KEY_LEN];
        let envelope = seal(&key, b"strata", b"self-test")
            .map_err(|_| StrataError::new(StrataStatus::Failure, "encryption failed"))?;
        let plaintext = open(&key, &envelope, b"self-test")
            .map_err(|_| StrataError::new(StrataStatus::Failure, "authentication failed"))?;
        if plaintext == b"strata" {
            Ok(())
        } else {
            Err(StrataError::new(
                StrataStatus::Failure,
                "roundtrip mismatch",
            ))
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_ffi::strata_buffer_free;

    #[test]
    fn ffi_round_trips() {
        let key = [3_u8; KEY_LEN];
        let plaintext = b"hello ffi";
        let aad = b"item";
        let mut sealed = StrataBuffer::empty();
        // SAFETY: all pointers are valid for the given lengths.
        let status = unsafe {
            strata_secure_store_seal(
                key.as_ptr(),
                key.len(),
                plaintext.as_ptr(),
                plaintext.len(),
                aad.as_ptr(),
                aad.len(),
                &raw mut sealed,
            )
        };
        assert_eq!(status, StrataStatus::Ok.code());

        // SAFETY: sealed was produced by seal and is freed exactly once below.
        let wire = unsafe { std::slice::from_raw_parts(sealed.ptr, sealed.len) }.to_vec();
        let mut opened = StrataBuffer::empty();
        // SAFETY: all pointers are valid for the given lengths.
        let status = unsafe {
            strata_secure_store_open(
                key.as_ptr(),
                key.len(),
                wire.as_ptr(),
                wire.len(),
                aad.as_ptr(),
                aad.len(),
                &raw mut opened,
            )
        };
        assert_eq!(status, StrataStatus::Ok.code());
        // SAFETY: opened is a fresh Rust allocation produced by open.
        let decoded = unsafe { std::slice::from_raw_parts(opened.ptr, opened.len) };
        assert_eq!(decoded, plaintext);

        // SAFETY: both buffers are owned and not used afterwards.
        unsafe {
            strata_buffer_free(sealed);
            strata_buffer_free(opened);
        }
    }

    #[test]
    fn ffi_rejects_bad_key_length() {
        let mut out = StrataBuffer::empty();
        // SAFETY: empty inputs; key length is checked before any read.
        let status = unsafe {
            strata_secure_store_seal(
                [0_u8; 4].as_ptr(),
                4,
                std::ptr::null(),
                0,
                std::ptr::null(),
                0,
                &raw mut out,
            )
        };
        assert_eq!(status, StrataStatus::InvalidArgument.code());
    }

    #[test]
    fn self_test_passes() {
        assert_eq!(strata_secure_store_self_test(), StrataStatus::Ok.code());
    }
}
