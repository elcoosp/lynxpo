#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PKG="$ROOT/packages/strata-nitro-secure-store"
CRATE=strata-m-secure-store
NDK="${ANDROID_NDK_HOME:-${ANDROID_HOME:?set ANDROID_HOME or ANDROID_NDK_HOME}/ndk/27.1.12297006}"
NDK_BIN="$NDK/toolchains/llvm/prebuilt/darwin-x86_64/bin"

cd "$ROOT"

cargo build -p "$CRATE" --release --target aarch64-apple-ios-sim
cargo build -p "$CRATE" --release --target x86_64-apple-ios
mkdir -p "$PKG/ios/vendor"
lipo -create \
  "target/aarch64-apple-ios-sim/release/libstrata_m_secure_store.a" \
  "target/x86_64-apple-ios/release/libstrata_m_secure_store.a" \
  -output "$PKG/ios/vendor/libstrata_m_secure_store.a"

build_android() {
  local abi="$1" target="$2" clang="$3"
  CC_aarch64_linux_android="$clang" \
  AR_aarch64_linux_android="$NDK_BIN/llvm-ar" \
  CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$clang" \
  CC_x86_64_linux_android="$clang" \
  AR_x86_64_linux_android="$NDK_BIN/llvm-ar" \
  CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$clang" \
  cargo build -p "$CRATE" --release --target "$target"
  mkdir -p "$PKG/android/src/main/jniLibs/$abi"
  cp "target/$target/release/libstrata_m_secure_store.so" \
    "$PKG/android/src/main/jniLibs/$abi/"
}

build_android arm64-v8a aarch64-linux-android "$NDK_BIN/aarch64-linux-android24-clang"
build_android x86_64 x86_64-linux-android "$NDK_BIN/x86_64-linux-android24-clang"
