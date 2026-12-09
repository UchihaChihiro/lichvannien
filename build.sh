#!/usr/bin/env bash
# Yêu cầu: Rust (rustup), Android SDK + NDK (đặt ANDROID_HOME), JDK 17, Gradle.
set -e
rustup target add aarch64-linux-android
command -v cargo-ndk >/dev/null || cargo install cargo-ndk
(cd rust && cargo ndk -t arm64-v8a -o ../android/app/src/main/jniLibs build --release)
cd android
[ -f gradlew ] || gradle wrapper --gradle-version 8.10.2
./gradlew assembleRelease
echo "APK: android/app/build/outputs/apk/release/app-release.apk"
