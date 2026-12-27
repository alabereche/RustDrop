#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
NDK_DIR="/opt/android-sdk/ndk/28.2.13676358"
NDK_BIN="$NDK_DIR/toolchains/llvm/prebuilt/linux-x86_64/bin"

echo "==> Running Rust core unit tests"
cargo test --manifest-path "$ROOT_DIR/rust-core/Cargo.toml"

echo "==> Building pure Rust arm64-v8a release library (16KB page aligned)"
export CC_aarch64_linux_android="$NDK_BIN/aarch64-linux-android24-clang"
export CXX_aarch64_linux_android="$NDK_BIN/aarch64-linux-android24-clang++"
export AR_aarch64_linux_android="$NDK_BIN/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK_BIN/aarch64-linux-android24-clang"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"

cargo build --manifest-path "$ROOT_DIR/rust-core/Cargo.toml" --target aarch64-linux-android --release

mkdir -p "$ROOT_DIR/app/src/main/jniLibs/arm64-v8a"
cp "$ROOT_DIR/rust-core/target/aarch64-linux-android/release/librustdrop_core.so" \
   "$ROOT_DIR/app/src/main/jniLibs/arm64-v8a/librustdrop_core.so"

echo "==> Building signed Android Release APK"
cd "$ROOT_DIR"
gradle assembleRelease --no-daemon --stacktrace

APK="$ROOT_DIR/app/build/outputs/apk/release/app-release.apk"
ls -lh "$APK"
echo "==> Done: $APK"
