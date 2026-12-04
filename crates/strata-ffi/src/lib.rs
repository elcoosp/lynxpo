//! `strata-ffi` — shared FFI scaffolding for Strata native module cores.
//!
//! Every Strata Rust core that crosses a native boundary (C-ABI for Swift,
//! JNI for Kotlin, NAPI for the Lynx/JS runtime) uses the conventions in this
//! crate so that error matching, string ownership and panic containment are
//! identical on all four targets.
//!
//! Invariants (AGENTS.md §9.1):
//! - no panic crosses an FFI boundary ([`guard`] + `catch_unwind`);
//! - strings cross as owned UTF-8 C strings or [`StrataBuffer`];
//! - every status is a stable [`StrataStatus`] code.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use std::any::Any;
use std::ffi::{CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Stable status codes returned across every FFI boundary.
///
/// The numeric values are part of the ABI: add new codes, never renumber.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrataStatus {
    /// The call succeeded.
    Ok = 0,
    /// A required argument was null, malformed or out of range.
    InvalidArgument = 1,
    /// The capability is not available on this platform (platform honesty).
    UnsupportedPlatform = 2,
    /// An OS API failed (I/O, keychain, permissions, …).
    PlatformError = 3,
    /// A Rust panic was caught at the boundary.
    Panic = 4,
    /// Any other recoverable failure.
    Failure = 5,
}

impl StrataStatus {
    /// The numeric ABI value.
    #[must_use]
    pub const fn code(self) -> i32 {
        self as i32
    }
}

/// A typed, FFI-safe error carried back to the host language.
#[derive(Debug, Clone)]
pub struct StrataError {
    status: StrataStatus,
    message: String,
}

impl StrataError {
    /// Build a new error with an explicit status.
    #[must_use]
    pub fn new(status: StrataStatus, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    /// The status code.
    #[must_use]
    pub fn status(&self) -> StrataStatus {
        self.status
    }

    /// The human-readable message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    fn from_panic(payload: &(dyn Any + Send)) -> Self {
        let message = if let Some(s) = payload.downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = payload.downcast_ref::<String>() {
            s.clone()
        } else {
            "unknown panic".to_string()
        };
        Self::new(StrataStatus::Panic, message)
    }
}

impl std::fmt::Display for StrataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.status.code(), self.message)
    }
}

impl std::error::Error for StrataError {}

/// Run `f`, converting any panic into a [`StrataError`] instead of unwinding
/// across the boundary.
///
/// # Errors
/// Returns [`StrataStatus::Panic`] if `f` panics.
pub fn guard<T>(f: impl FnOnce() -> T) -> Result<T, StrataError> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|p| StrataError::from_panic(p.as_ref()))
}

/// An owned byte buffer handed to the host.
///
/// The host must release it with [`strata_buffer_free`].
#[repr(C)]
#[derive(Debug)]
pub struct StrataBuffer {
    /// Pointer to the first byte (may be null when empty).
    pub ptr: *mut u8,
    /// Number of initialised bytes.
    pub len: usize,
    /// Allocated capacity in bytes.
    pub capacity: usize,
}

impl StrataBuffer {
    /// An empty buffer (null pointer, zero length).
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            ptr: std::ptr::null_mut(),
            len: 0,
            capacity: 0,
        }
    }

    /// Take ownership of a `Vec<u8>` and hand it to the host.
    #[must_use]
    pub fn from_vec(mut v: Vec<u8>) -> Self {
        v.shrink_to_fit();
        let len = v.len();
        let capacity = v.capacity();
        let ptr = v.as_mut_ptr();
        std::mem::forget(v);
        Self { ptr, len, capacity }
    }

    /// Reclaim the buffer as a `Vec<u8>`.
    ///
    /// # Safety
    /// `self` must have been produced by [`StrataBuffer::from_vec`] (or be
    /// [`StrataBuffer::empty`]) and must not be used afterwards. `ptr` must be
    /// valid for `capacity` bytes allocated by the Rust allocator.
    #[must_use]
    pub unsafe fn into_vec(self) -> Vec<u8> {
        if self.ptr.is_null() {
            return Vec::new();
        }
        // SAFETY: upheld by the caller contract above.
        unsafe { Vec::from_raw_parts(self.ptr, self.len, self.capacity) }
    }
}

/// Convert a `&str` into an owned null-terminated C string.
///
/// Returns null on failure (the string contained an interior NUL).
#[must_use]
pub fn to_c_string(value: &str) -> *mut c_char {
    match CString::new(value) {
        Ok(c) => c.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Free a string previously returned by [`to_c_string`].
///
/// # Safety
/// `ptr` must be null or a pointer returned by [`to_c_string`] that has not
/// already been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strata_string_free(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    // SAFETY: caller guarantees `ptr` came from `CString::into_raw`.
    drop(unsafe { CString::from_raw(ptr) });
}

/// Free a buffer previously returned by [`StrataBuffer::from_vec`].
///
/// # Safety
/// `buffer` must be null or produced by [`StrataBuffer::from_vec`] and not
/// freed already.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strata_buffer_free(buffer: StrataBuffer) {
    if buffer.ptr.is_null() {
        return;
    }
    // SAFETY: caller guarantees the buffer is an owned Rust allocation.
    drop(unsafe { buffer.into_vec() });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_catches_panic() {
        let err = guard::<()>(|| panic!("boom")).unwrap_err();
        assert_eq!(err.status(), StrataStatus::Panic);
        assert!(err.message().contains("boom"));
    }

    #[test]
    fn guard_passes_value() {
        assert_eq!(guard(|| 40 + 2).unwrap(), 42);
    }

    #[test]
    fn buffer_roundtrip() {
        let buf = StrataBuffer::from_vec(vec![1, 2, 3]);
        // SAFETY: buffer was just produced by from_vec.
        let v = unsafe { buf.into_vec() };
        assert_eq!(v, vec![1, 2, 3]);
    }

    #[test]
    fn c_string_roundtrip() {
        let ptr = to_c_string("strata");
        assert!(!ptr.is_null());
        // SAFETY: ptr came from to_c_string and is freed once here.
        unsafe { strata_string_free(ptr) };
    }
}
