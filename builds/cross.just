# ----------------------------------------------------------------------
# RELEASE BUILDS for non-host platforms
#   - Linux + Windows are produced via Docker (`docker-*` recipes below).
#   - macOS is built natively on the host (`cross-macos-*` recipes below).
#
# Umbrella recipes orchestrate both:
#   On an ARM machine:  just cross-arm    (docker linux-arm64 + windows-arm64 + native macos-arm64)
#   On an x86 machine:  just cross-x86    (docker linux-x86   + windows-x86   + native macos-x86)
#
# Naming: anything that runs `docker build` / `docker run` is `docker-*`.
# Native macOS builds keep `cross-macos-*` (no docker involved).
# ----------------------------------------------------------------------

# Build all 3 binaries for ARM
[group('cross')]
cross-arm: docker-linux-arm64 docker-windows-arm64 cross-macos-arm64

# Build all 3 binaries for x86
[group('cross')]
cross-x86: docker-linux-x86 docker-windows-x86 cross-macos-x86

# Default: build for current arch
[group('cross')]
cross:
	#!/usr/bin/env bash
	set -euo pipefail
	arch=$(uname -m)
	case "$arch" in
		aarch64|arm64) just cross-arm ;;
		x86_64)        just cross-x86 ;;
		*) echo "Unsupported architecture: $arch"; exit 1 ;;
	esac

# ----------------------------------------------------------------------
# Dockerfiles install tools only. Cargo runs after the aggregate source tree is
# mounted at /workspace, with sotf as the container working directory.
# BASE DOCKER IMAGES (system dependencies + pinned Rust toolchain)
# ----------------------------------------------------------------------

[group('docker')]
docker-base-linux-arm64:
	@echo "Building base Docker image for Linux ARM64 (gnu)..."
	docker build -t sotf-base-linux-arm64 \
		-f builds/from_macos_arm/Dockerfile.base.aarch64-unknown-linux-gnu ..

[group('docker')]
docker-base-linux-x86:
	@echo "Building base Docker image for Linux x86_64..."
	docker build --platform linux/amd64 -t sotf-base-linux-x86 \
		-f builds/from_macos_arm/Dockerfile.base.x86_64-unknown-linux-musl ..

[group('docker')]
docker-base-linux-arm64-gnu:
	@echo "Building base Docker image for Linux ARM64 (gnu)..."
	docker build -t sotf-base-linux-arm64-gnu \
		-f builds/from_macos_arm/Dockerfile.base.aarch64-unknown-linux-gnu ..

[group('docker')]
docker-base-linux-x86-gnu:
	@echo "Building base Docker image for Linux x86_64 (gnu)..."
	docker build -t sotf-base-linux-x86-gnu \
		-f builds/from_macos_arm/Dockerfile.base.x86_64-unknown-linux-gnu ..

[group('docker')]
docker-base-win-arm64:
	@echo "Building base Docker image for Windows ARM64..."
	docker build -t sotf-base-win-arm64 \
		-f builds/from_macos_arm/Dockerfile.base.aarch64-pc-windows-gnullvm ..

[group('docker')]
docker-base-win-x86:
	@echo "Building base Docker image for Windows x86_64..."
	docker build --platform linux/amd64 -t sotf-base-win-x86 \
		-f builds/from_macos_arm/Dockerfile.base.x86_64-pc-windows-gnullvm ..

# ----------------------------------------------------------------------
# LINUX (AppImage + tarball via Docker)
# ----------------------------------------------------------------------

[group('docker')]
docker-linux-x86-distros: docker-linux-x86-ubuntu-24-04 docker-linux-x86-ubuntu-26-04 docker-linux-x86-debian-latest docker-linux-x86-alpine-latest

[group('docker')]
docker-linux-x86-ubuntu-24-04:
	just _docker-linux-x86-debian-distro ubuntu-24-04 ubuntu:24.04

[group('docker')]
docker-linux-x86-ubuntu-26-04:
	just _docker-linux-x86-debian-distro ubuntu-26-04 ubuntu:26.04

[group('docker')]
docker-linux-x86-debian-latest:
	just _docker-linux-x86-debian-distro debian-latest debian:latest

[group('docker')]
docker-linux-x86-alpine-latest:
	#!/usr/bin/env bash
	set -euo pipefail
	image="sotf-linux-x86-alpine-latest"
	volume="sotf-target-linux-x86-alpine-latest"
	version=$(grep -m1 '^version = ' Cargo.toml | sed 's/version = "\(.*\)"/\1/')
	out_dir="dist/linux-distros/alpine-latest"
	echo "Building Docker image for Alpine latest..."
	docker build --platform linux/amd64 -t "$image" \
		-f builds/linux-distros/Dockerfile.alpine-x86_64 ..
	echo "Building TUI in Docker container..."
	docker run --rm --platform linux/amd64 \
		-v "$(pwd)/..":/workspace \
		-v "$volume":/build-target \
		-w /workspace/sotf \
		-e CARGO_TARGET_DIR=/build-target \
		"$image" ./scripts/build-linux.sh --tui-only
	mkdir -p "$out_dir"
	for artifact in \
		"dist/sotf-desktop-${version}-linux-x86_64.tar.gz"; do
		[ -f "$artifact" ] && cp "$artifact" "$out_dir/"
	done
	echo "Copied distro outputs to: $out_dir"
	echo "Done! Output in: dist/"

[group('docker')]
_docker-linux-x86-debian-distro distro base_image:
	#!/usr/bin/env bash
	set -euo pipefail
	image="sotf-linux-x86-{{distro}}"
	volume="sotf-target-linux-x86-{{distro}}"
	version=$(grep -m1 '^version = ' Cargo.toml | sed 's/version = "\(.*\)"/\1/')
	out_dir="dist/linux-distros/{{distro}}"
	just prepare-shared-report
	echo "Building Docker image for {{base_image}}..."
	docker build --platform linux/amd64 \
		--build-arg BASE_IMAGE="{{base_image}}" \
		-t "$image" \
		-f builds/linux-distros/Dockerfile.debian-x86_64-gnu ..
	echo "Building AppImage, .deb, and tarball in Docker container..."
	docker run --rm --platform linux/amd64 \
		-v "$(pwd)/..":/workspace \
		-v "$volume":/build-target \
		-w /workspace/sotf \
		-e CARGO_TARGET_DIR=/build-target \
		"$image" ./scripts/build-linux.sh --appimage --deb
	mkdir -p "$out_dir"
	for artifact in \
		"dist/sotf-desktop-${version}-linux-x86_64.tar.gz" \
		"dist/sotf-desktop-${version}-linux-x86_64.AppImage" \
		"dist/sotf-desktop_${version}_amd64.deb"; do
		[ -f "$artifact" ] && cp "$artifact" "$out_dir/"
	done
	echo "Copied distro outputs to: $out_dir"
	echo "Done! Output in: dist/"

# Linux ARM64: AppImage + tarball → dist/
# Use the GNU/Linux image for release packaging. The static musl image cannot
# provide the ALSA pkg-config metadata needed by cpal/alsa-sys.
# dist/ is staged in the container filesystem (/tmp/sotf-dist) and copied back
# at the end: linuxdeploy overwrites files it copied read-only into the
# AppDir, which Docker Desktop's VirtioFS bind mount rejects with EACCES
# (container root has no DAC override there). Native container FS is also
# much faster for the AppDir's many small files.
[group('docker')]
docker-linux-arm64: prepare-shared-report docker-base-linux-arm64
	@echo "Building Docker image..."
	docker build -t sotf-linux-arm64 -f builds/from_macos_arm/Dockerfile.aarch64-unknown-linux-gnu ..
	@echo "Building in Docker container..."
	docker run --rm -v "$(pwd)/..":/workspace -v sotf-target-linux-arm64:/build-target -w /workspace/sotf \
		-e CARGO_TARGET_DIR=/build-target \
		sotf-linux-arm64 bash -c './scripts/build-linux.sh --appimage --dist-dir=/tmp/sotf-dist && mkdir -p dist && cp -a /tmp/sotf-dist/. dist/'
	@echo "Done! Output in: dist/"

# Linux x86_64: AppImage + tarball → dist/
# On native x86_64: full build with AppImage (GNU image; the musl image lacks
# the fontconfig/GTK pkg-config metadata the desktop app needs).
# On ARM (macOS): TUI-only tarball via QEMU (musl image).
[group('docker')]
docker-linux-x86: docker-base-linux-x86-gnu
	#!/usr/bin/env bash
	set -euo pipefail
	host_arch=$(uname -m)
	echo "Building Docker image..."
	if [ "$host_arch" = "x86_64" ]; then
		just prepare-shared-report
		docker build -t sotf-linux-x86-gnu -f builds/from_macos_arm/Dockerfile.x86_64-unknown-linux-gnu ..
		echo "Building in Docker container..."
		# Stage dist/ in the container FS (see docker-linux-arm64).
		docker run --rm -v "$(pwd)/..":/workspace -v sotf-target-linux-x86-gnu:/build-target -w /workspace/sotf \
			-e CARGO_TARGET_DIR=/build-target \
			sotf-linux-x86-gnu bash -c './scripts/build-linux.sh --appimage --dist-dir=/tmp/sotf-dist && mkdir -p dist && cp -a /tmp/sotf-dist/. dist/'
	else
		docker build --platform linux/amd64 -t sotf-linux-x86 -f builds/from_macos_arm/Dockerfile.x86_64-unknown-linux-musl ..
		echo "Building in Docker container (QEMU)..."
		docker run --rm --platform linux/amd64 -v "$(pwd)/..":/workspace -v sotf-target-linux-x86:/build-target -w /workspace/sotf \
			-e CARGO_TARGET_DIR=/build-target \
			sotf-linux-x86 ./scripts/build-linux.sh --tui-only
	fi
	echo "Done! Output in: dist/"

# Debug: open interactive shell in Linux x86 container
[group('docker')]
docker-debug-linux-x86: docker-base-linux-x86-gnu
	@echo "Building Docker image..."
	docker build -t sotf-linux-x86-gnu -f builds/from_macos_arm/Dockerfile.x86_64-unknown-linux-gnu ..
	@echo "Starting interactive shell..."
	docker run -it --rm -v "$(pwd)/..":/workspace -w /workspace/sotf sotf-linux-x86-gnu /bin/bash

# ----------------------------------------------------------------------
# WINDOWS (cross-compiled in Docker via llvm-mingw)
# ----------------------------------------------------------------------

# Windows ARM64: sotf-tui.exe + MSIX (desktop + TUI) → dist/
# Set WINDOWS_CERT_FILE and WINDOWS_CERT_PASSWORD to use a CA cert; otherwise self-signed is auto-generated.
# Set SOTF_MSIX_SIGN=0 to build an unsigned MSIX (used by build-release-local.sh --skip-sign).
[group('docker')]
docker-windows-arm64: prepare-shared-report docker-base-win-arm64
	#!/usr/bin/env bash
	set -euo pipefail
	VERSION=$(grep -m1 '^version = ' Cargo.toml | sed 's/version = "\(.*\)"/\1/')
	echo "Building Docker image..."
	docker build -t sotf-win-arm64 -f builds/from_macos_arm/Dockerfile.aarch64-pc-windows-gnullvm ..
	echo "Building in Docker container..."
	mkdir -p dist
	msix_sign_flag="--sign"
	[ "${SOTF_MSIX_SIGN:-1}" = "0" ] && msix_sign_flag=""
	docker_env=(-e CARGO_TARGET_DIR=/build-target -e MSIX_SIGN_FLAG="$msix_sign_flag")
	# Forward CA cert env vars into Docker if set
	if [ -n "${WINDOWS_CERT_FILE:-}" ]; then
		docker_env+=(-e WINDOWS_CERT_FILE -e WINDOWS_CERT_PASSWORD)
		[ -n "${WINDOWS_TIMESTAMP_URL:-}" ] && docker_env+=(-e WINDOWS_TIMESTAMP_URL)
	fi
	# Release cuts use the `dist` profile (fat LTO + codegen-units=1).
	# Artifacts land in /build-target/<triple>/dist/ instead of .../release/.
	# build-msix.sh stages both sotf-desktop.exe and sotf-tui.exe; the MSIX
	# manifest declares the desktop app, so both binaries must be built.
	docker run --rm -v "$(pwd)/..":/workspace -v sotf-target-win-arm64:/build-target -w /workspace/sotf "${docker_env[@]}" sotf-win-arm64 \
		bash -c 'cargo build --profile dist --target aarch64-pc-windows-gnullvm -p sotf-tui --no-default-features --features iamf,streaming,hls,tidal,spotify --bin sotf-tui && cargo build --profile dist --target aarch64-pc-windows-gnullvm -p sotf-gpui --bin sotf-desktop --features shipping && cargo build --profile dist --manifest-path /workspace/sotf-daw/Cargo.toml --target-dir /build-target --target aarch64-pc-windows-gnullvm -p sotf-host --bin sotf-external-plugin-worker --bin sotf-windows-sandbox-launcher && ./scripts/build-msix.sh $MSIX_SIGN_FLAG --build-dir /build-target/aarch64-pc-windows-gnullvm/dist --arch arm64 && cp /build-target/aarch64-pc-windows-gnullvm/dist/sotf-tui.exe dist/'
	mv "dist/sotf-tui.exe" "dist/sotf-tui-${VERSION}-windows-arm64.exe"
	echo "Done! dist/sotf-tui-${VERSION}-windows-arm64.exe + MSIX in dist/"

# Windows x86_64: sotf-tui.exe + MSIX (desktop + TUI) → dist/
# Set WINDOWS_CERT_FILE and WINDOWS_CERT_PASSWORD to use a CA cert; otherwise self-signed is auto-generated.
# Set SOTF_MSIX_SIGN=0 to build an unsigned MSIX (used by build-release-local.sh --skip-sign).
[group('docker')]
docker-windows-x86: prepare-shared-report docker-base-win-x86
	#!/usr/bin/env bash
	set -euo pipefail
	VERSION=$(grep -m1 '^version = ' Cargo.toml | sed 's/version = "\(.*\)"/\1/')
	echo "Building Docker image..."
	docker build --platform linux/amd64 -t sotf-win-x86 -f builds/from_macos_arm/Dockerfile.x86_64-pc-windows-gnullvm ..
	echo "Building in Docker container..."
	mkdir -p dist
	msix_sign_flag="--sign"
	[ "${SOTF_MSIX_SIGN:-1}" = "0" ] && msix_sign_flag=""
	docker_env=(-e CARGO_TARGET_DIR=/build-target -e MSIX_SIGN_FLAG="$msix_sign_flag")
	# Forward CA cert env vars into Docker if set
	if [ -n "${WINDOWS_CERT_FILE:-}" ]; then
		docker_env+=(-e WINDOWS_CERT_FILE -e WINDOWS_CERT_PASSWORD)
		[ -n "${WINDOWS_TIMESTAMP_URL:-}" ] && docker_env+=(-e WINDOWS_TIMESTAMP_URL)
	fi
	# Release cuts use the `dist` profile (fat LTO + codegen-units=1).
	# build-msix.sh stages both sotf-desktop.exe and sotf-tui.exe; the MSIX
	# manifest declares the desktop app, so both binaries must be built.
	docker run --rm --platform linux/amd64 -v "$(pwd)/..":/workspace -v sotf-target-win-x86:/build-target -w /workspace/sotf "${docker_env[@]}" sotf-win-x86 \
		bash -c 'cargo build --profile dist --target x86_64-pc-windows-gnullvm -p sotf-tui --no-default-features --features iamf,streaming,hls,tidal,spotify --bin sotf-tui && cargo build --profile dist --target x86_64-pc-windows-gnullvm -p sotf-gpui --bin sotf-desktop --features shipping && cargo build --profile dist --manifest-path /workspace/sotf-daw/Cargo.toml --target-dir /build-target --target x86_64-pc-windows-gnullvm -p sotf-host --bin sotf-external-plugin-worker --bin sotf-windows-sandbox-launcher && ./scripts/build-msix.sh $MSIX_SIGN_FLAG --build-dir /build-target/x86_64-pc-windows-gnullvm/dist --arch x86_64 && cp /build-target/x86_64-pc-windows-gnullvm/dist/sotf-tui.exe dist/'
	mv "dist/sotf-tui.exe" "dist/sotf-tui-${VERSION}-windows-x86_64.exe"
	echo "Done! dist/sotf-tui-${VERSION}-windows-x86_64.exe + MSIX in dist/"

# ----------------------------------------------------------------------
# MACOS (native build, outputs to dist/)
# ----------------------------------------------------------------------

# macOS ARM64: SotF DMG + sotf-tui → dist/
[group('cross')]
cross-macos-arm64: prepare-shared-report
	#!/usr/bin/env bash
	set -euo pipefail
	source scripts/lib/macos_plugin_helpers.sh
	VERSION=$(grep -m1 '^version = ' Cargo.toml | sed 's/version = "\(.*\)"/\1/')
	echo "Building macOS ARM64 binaries (profile=dist)..."
	rustup target add aarch64-apple-darwin 2>/dev/null || true
	# Release cuts use the `dist` profile (fat LTO + codegen-units=1).
	cargo build --profile dist --target aarch64-apple-darwin -p sotf-tui --features hal,onnx,iamf,tidal,spotify
	cargo build --profile dist --target aarch64-apple-darwin -p sotf-gpui --features shipping,hal,onnx
	build_macos_plugin_helpers "../sotf-daw" "target" aarch64-apple-darwin
	mkdir -p dist
	cp target/aarch64-apple-darwin/dist/sotf-tui "dist/sotf-tui-${VERSION}-macos-arm64"
	cp target/aarch64-apple-darwin/dist/sotf-desktop "dist/sotf-desktop-${VERSION}-macos-arm64"
	echo "Building DMG..."
	./scripts/build-dmg-sotf.sh --arch arm64 --binary target/aarch64-apple-darwin/dist/sotf-desktop
	echo "Done! Binaries and DMG copied to dist/"

# macOS x86_64: SotF DMG + sotf-tui → dist/
[group('cross')]
cross-macos-x86: prepare-shared-report
	#!/usr/bin/env bash
	set -euo pipefail
	source scripts/lib/macos_plugin_helpers.sh
	VERSION=$(grep -m1 '^version = ' Cargo.toml | sed 's/version = "\(.*\)"/\1/')
	echo "Building macOS x86_64 binaries (profile=dist)..."
	rustup target add x86_64-apple-darwin 2>/dev/null || true
	# Release cuts use the `dist` profile (fat LTO + codegen-units=1).
	cargo build --profile dist --target x86_64-apple-darwin -p sotf-tui --features hal,iamf,tidal,spotify
	cargo build --profile dist --target x86_64-apple-darwin -p sotf-gpui --features shipping,hal
	build_macos_plugin_helpers "../sotf-daw" "target" x86_64-apple-darwin
	mkdir -p dist
	cp target/x86_64-apple-darwin/dist/sotf-tui "dist/sotf-tui-${VERSION}-macos-x86_64"
	cp target/x86_64-apple-darwin/dist/sotf-desktop "dist/sotf-desktop-${VERSION}-macos-x86_64"
	echo "Building DMG..."
	./scripts/build-dmg-sotf.sh --arch x86_64 --binary target/x86_64-apple-darwin/dist/sotf-desktop
	echo "Done! Binaries and DMG copied to dist/"

# macOS DMG (build only, sign separately with sign-macos.sh)
[group('cross')]
cross-macos-dmg:
	./scripts/build-dmg-sotf.sh

# ----------------------------------------------------------------------
# DEMO ZIP
# ----------------------------------------------------------------------

# Create sotf-demo.zip with demo music files
[group('build')]
build-demo-zip:
	#!/usr/bin/env bash
	set -euo pipefail
	echo "Creating sotf-demo.zip..."
	mkdir -p dist/sotf-demo/music
	cp data_tests/audio/*.flac dist/sotf-demo/music/
	cp data_tests/audio/*.wav dist/sotf-demo/music/
	if [ -f data_tests/audio/README.md ]; then
		cp data_tests/audio/README.md dist/sotf-demo/music/
	fi
	cd dist && zip -r sotf-demo.zip sotf-demo/
	rm -rf sotf-demo
	echo "Done! dist/sotf-demo.zip"
