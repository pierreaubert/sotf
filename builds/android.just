# Android builds (crates/app-android)

# Build SotF Android debug APK (arm64-v8a by default; override via SOTF_ANDROID_ABIS)
[group('android')]
android-debug abis="arm64-v8a":
	./scripts/build-android.sh --debug --abis "{{abis}}"

# Build SotF Android release APK (signs automatically when ANDROID_KEYSTORE_* env vars are set)
[group('android')]
android-release abis="arm64-v8a":
	./scripts/build-android.sh --release --abis "{{abis}}"

# Build SotF Android release APK + Google Play App Bundle (.aab)
[group('android')]
android-bundle abis="arm64-v8a":
	./scripts/build-android.sh --release --aab --abis "{{abis}}"

# Build and install SotF Android debug APK onto a connected adb device/emulator
[group('android')]
android-install abis="arm64-v8a": (android-debug abis)
	#!/usr/bin/env bash
	set -euo pipefail
	VERSION=$(grep -m1 '^version = ' Cargo.toml | sed 's/version = "\(.*\)"/\1/')
	ABI_SLUG=$(printf '%s' "{{abis}}" | tr ',' '+')
	adb install -r "dist/sotf-${VERSION}-android-${ABI_SLUG}-debug.apk"
