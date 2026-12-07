# iOS builds

# ----------------------------------------------------------------------
# SOTF iOS App (crates/app-ios)
# ----------------------------------------------------------------------

# Build SotF iOS Rust static library for simulator (arm64)
[group('ios')]
ios-rust-sim:
	cargo build -p sotf-ios --target aarch64-apple-ios-sim --release

# Build SotF iOS Rust static library for device (arm64)
[group('ios')]
ios-rust-device:
	cargo build -p sotf-ios --target aarch64-apple-ios --release

# Build SotF iOS Rust lib and copy to Xcode project (simulator)
[group('ios')]
ios-build-rust-sim: ios-rust-sim
	#!/usr/bin/env bash
	set -euo pipefail
	IOS_DIR="crates/app-ios/ios"
	mkdir -p "$IOS_DIR/lib"
	cp "${CARGO_TARGET_DIR:-target}/aarch64-apple-ios-sim/release/libsotf_ios.a" "$IOS_DIR/lib/"
	echo "Copied libsotf_ios.a to $IOS_DIR/lib/"

# Build SotF iOS Rust lib and copy to Xcode project (device)
[group('ios')]
ios-build-rust-device: ios-rust-device
	#!/usr/bin/env bash
	set -euo pipefail
	IOS_DIR="crates/app-ios/ios"
	mkdir -p "$IOS_DIR/lib"
	cp "${CARGO_TARGET_DIR:-target}/aarch64-apple-ios/release/libsotf_ios.a" "$IOS_DIR/lib/"
	echo "Copied libsotf_ios.a to $IOS_DIR/lib/"

# Generate SotF iOS Xcode project with XcodeGen
[group('ios')]
ios-xcodegen:
	#!/usr/bin/env bash
	set -euo pipefail
	cd crates/app-ios/ios
	if [ ! -d "SotFPlayer.xcodeproj" ] || [ "project.yml" -nt "SotFPlayer.xcodeproj/project.pbxproj" ]; then
		echo "Generating Xcode project..."
		xcodegen generate
	else
		echo "Xcode project is up to date"
	fi

# Build SotF iOS app for simulator
[group('ios')]
ios-build-sim: ios-build-rust-sim ios-xcodegen
	#!/usr/bin/env bash
	set -euo pipefail
	cd crates/app-ios/ios
	xcodebuild -project SotFPlayer.xcodeproj \
		-scheme SotFPlayer \
		-configuration Release \
		-sdk iphonesimulator \
		-arch arm64 \
		build

# Build SotF iOS app for device
[group('ios')]
ios-build-device: ios-build-rust-device ios-xcodegen
	#!/usr/bin/env bash
	set -euo pipefail
	cd crates/app-ios/ios
	xcodebuild -project SotFPlayer.xcodeproj \
		-scheme SotFPlayer \
		-configuration Release \
		-sdk iphoneos \
		-arch arm64 \
		build

# ----------------------------------------------------------------------
# GPUI UI Kit Showcase (../gpui-toolkit sibling workspace)
# ----------------------------------------------------------------------
# The Showcase app lives in the gpui-toolkit repo with its own recipes.
# These targets delegate there so `just ios-sim` / `just ios-device` keep
# building both apps. Requires a sibling checkout of gpui-toolkit.

# Build Showcase iOS Rust static library for simulator (arm64)
[group('ios')]
showcase-rust-sim:
	cd ../gpui-toolkit && just showcase-rust-sim

# Build Showcase iOS Rust static library for device (arm64)
[group('ios')]
showcase-rust-device:
	cd ../gpui-toolkit && just showcase-rust-device

# Build Showcase iOS Rust lib and copy to Xcode project (simulator)
[group('ios')]
showcase-build-rust-sim:
	cd ../gpui-toolkit && just showcase-build-rust-sim

# Build Showcase iOS Rust lib and copy to Xcode project (device)
[group('ios')]
showcase-build-rust-device:
	cd ../gpui-toolkit && just showcase-build-rust-device

# Generate Showcase iOS Xcode project with XcodeGen
[group('ios')]
showcase-xcodegen:
	cd ../gpui-toolkit && just showcase-xcodegen

# Build Showcase iOS app for simulator
[group('ios')]
showcase-build-sim:
	cd ../gpui-toolkit && just showcase-build-sim

# Build Showcase iOS app for device
[group('ios')]
showcase-build-device:
	cd ../gpui-toolkit && just showcase-build-device

# ----------------------------------------------------------------------
# Aggregate targets
# ----------------------------------------------------------------------

# Build SotF iOS app for simulator (decoupled from sibling gpui-toolkit checkout)
[group('ios')]
ios-sim: ios-build-sim
	@echo "SotF iOS simulator build complete"

# Build SotF iOS app for device (decoupled from sibling gpui-toolkit checkout)
[group('ios')]
ios-device: ios-build-device
	@echo "SotF iOS device build complete"

# Build both SotF and gpui-toolkit Showcase iOS apps for simulator
[group('ios')]
ios-sim-all: ios-build-sim showcase-build-sim
	@echo "All iOS simulator builds complete"

# Build both SotF and gpui-toolkit Showcase iOS apps for device
[group('ios')]
ios-device-all: ios-build-device showcase-build-device
	@echo "All iOS device builds complete"

# Archive SotF iOS app for distribution (.xcarchive in dist/)
[group('ios')]
ios-archive: ios-build-rust-device ios-xcodegen
	#!/usr/bin/env bash
	set -euo pipefail
	VERSION=$(grep -m1 '^version = ' Cargo.toml | sed 's/version = "\(.*\)"/\1/')
	ARCHIVE_PATH="$(pwd)/dist/SotFPlayer-${VERSION}.xcarchive"
	mkdir -p dist
	rm -rf "$ARCHIVE_PATH"
	cd crates/app-ios/ios
	xcodebuild -project SotFPlayer.xcodeproj \
		-scheme SotFPlayer \
		-configuration Release \
		-sdk iphoneos \
		-destination "generic/platform=iOS" \
		-archivePath "$ARCHIVE_PATH" \
		archive
	echo "Created iOS archive: $ARCHIVE_PATH"

# Export signed SotF iOS .ipa to dist/ (customize via IOS_EXPORT_OPTIONS_PLIST or IOS_EXPORT_METHOD)
[group('ios')]
dist-ios-ipa: ios-archive
	#!/usr/bin/env bash
	set -euo pipefail
	VERSION=$(grep -m1 '^version = ' Cargo.toml | sed 's/version = "\(.*\)"/\1/')
	ARCHIVE_PATH="$(pwd)/dist/SotFPlayer-${VERSION}.xcarchive"
	EXPORT_DIR="$(pwd)/dist/ios-export-${VERSION}"
	EXPORT_METHOD="${IOS_EXPORT_METHOD:-app-store-connect}"
	EXPORT_PLIST="${IOS_EXPORT_OPTIONS_PLIST:-}"
	rm -rf "$EXPORT_DIR"
	mkdir -p "$EXPORT_DIR"
	cleanup_plist=""
	if [ -z "$EXPORT_PLIST" ]; then
		EXPORT_PLIST="$EXPORT_DIR/ExportOptions.plist"
		cleanup_plist="$EXPORT_PLIST"
		cat > "$EXPORT_PLIST" <<-PLIST
	<?xml version="1.0" encoding="UTF-8"?>
	<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
	<plist version="1.0">
	<dict>
		<key>method</key>
		<string>${EXPORT_METHOD}</string>
		<key>signingStyle</key>
		<string>automatic</string>
	</dict>
	</plist>
	PLIST
	fi
	xcodebuild -exportArchive \
		-archivePath "$ARCHIVE_PATH" \
		-exportOptionsPlist "$EXPORT_PLIST" \
		-exportPath "$EXPORT_DIR"
	[ -n "$cleanup_plist" ] && rm -f "$cleanup_plist"
	IPA_SRC=$(find "$EXPORT_DIR" -maxdepth 1 -name '*.ipa' | head -n 1)
	if [ -n "$IPA_SRC" ] && [ -f "$IPA_SRC" ]; then
		cp "$IPA_SRC" "dist/sotf-${VERSION}-ios-arm64.ipa"
		echo "Exported IPA: dist/sotf-${VERSION}-ios-arm64.ipa"
	fi
