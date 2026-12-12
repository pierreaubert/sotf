#!/bin/bash
#
# Build script for SotF Player Linux application
# Creates a distributable tarball with the GPUI binary
#
# Usage:
#   ./build-linux.sh                    # Build release binary (native Linux)
#   ./build-linux.sh --cross            # Cross-compile from macOS ARM
#   ./build-linux.sh --cross-arm64      # Cross-compile for Linux ARM64 from macOS
#   ./build-linux.sh --appimage         # Build and create AppImage (native Linux only)
#   ./build-linux.sh --deb              # Build and create .deb package (Debian/Ubuntu)
#   ./build-linux.sh --install-tools    # Download and install linuxdeploy
#
# Prerequisites:
#   - Rust toolchain
#   - Linux build dependencies (see justfile: install-ubuntu-common)
#   - For cross-compilation: cross tool (cargo install cross)
#   - For AppImage: linuxdeploy (auto-downloaded if missing, or use --install-tools)
#   - For .deb: dpkg-deb (usually pre-installed on Debian/Ubuntu)
#

set -euo pipefail

# Configuration
# APP_NAME is used as the dist filename prefix (lowercase, hyphenated).
# BINARY_NAME must match the [[bin]] name in crates/app-gpui/Cargo.toml.
APP_NAME="sotf-desktop"
BINARY_NAME="sotf-desktop"
PACKAGE_NAME="sotf-gpui"
TUI_BINARY_NAME="sotf-tui"
TUI_PACKAGE_NAME="sotf-tui"
WORKER_BINARY_NAME="sotf-external-plugin-worker"

# Paths
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

# shellcheck source=lib/common.sh
source "$SCRIPT_DIR/lib/common.sh"
source "$PROJECT_ROOT/../sotf-daw/scripts/lib/nnnoiseless_model_notices.sh"

# Extract version from root Cargo.toml
VERSION=$(sotf_version "$PROJECT_ROOT")
if [ -z "$VERSION" ]; then
    echo "ERROR: Could not extract version from Cargo.toml"
    exit 1
fi

# Build options
CROSS_COMPILE=false
CROSS_ARM64=false
CREATE_APPIMAGE=false
CREATE_DEB=false
INSTALL_TOOLS=false
SIGN=false
CLEAN=false
TUI_ONLY=false
TARGET=""
BUILD_DIR=""
# Output directory. The Docker recipes point this at a container-local path
# (SOTF_DIST_DIR or --dist-dir) because linuxdeploy cannot overwrite the
# read-only files it copied into the AppDir on Docker Desktop's VirtioFS.
DIST_DIR="${SOTF_DIST_DIR:-$PROJECT_ROOT/dist}"
TOOLS_DIR="$PROJECT_ROOT/tools"
ASSETS_DIR="$PROJECT_ROOT/builds/linux"

# Resolve notices without assuming a sibling layout, so running this
# script from another cwd still finds the canonical font notice.
# gpui-d3rs is a git dependency (see Cargo.toml/Cargo.lock); its license
# comes from the pinned cargo checkout via sotf_gpui_d3rs_license in
# scripts/lib/common.sh, never from a sibling checkout on disk.
validate_linux_third_party_notice_sources() {
    local fonts_notice="$PROJECT_ROOT/crates/app-gpui/assets/fonts/THIRD_PARTY_NOTICES.txt"
    local toolkit_license
    toolkit_license="$(sotf_gpui_d3rs_license "$PROJECT_ROOT")" || toolkit_license=""
    validate_nnnoiseless_model_notice_sources "$PROJECT_ROOT/../sotf-daw" || return 1
    if [ -z "$toolkit_license" ]; then
        log_error "Could not resolve the gpui-d3rs package via cargo metadata (see Cargo.lock)"
        return 1
    fi
    local source
    for source in "$fonts_notice" "$toolkit_license"; do
        if [ ! -s "$source" ]; then
            log_error "Required third-party notice input is missing or empty: $source"
            return 1
        fi
    done
}

stage_linux_third_party_notices() {
    local destination="$1"
    local fonts_notice="$PROJECT_ROOT/crates/app-gpui/assets/fonts/THIRD_PARTY_NOTICES.txt"
    local toolkit_license
    toolkit_license="$(sotf_gpui_d3rs_license "$PROJECT_ROOT")" || toolkit_license=""
    validate_linux_third_party_notice_sources || return 1
    mkdir -p "$destination"
    cp "$fonts_notice" "$destination/THIRD_PARTY_NOTICES.txt"
    cp "$toolkit_license" "$destination/DejaVu-LICENSE"
    stage_nnnoiseless_model_notices "$PROJECT_ROOT/../sotf-daw" "$destination"
}

# linuxdeploy tool configuration
LINUXDEPLOY_VERSION="continuous"
LINUXDEPLOY_BIN=""

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --cross)
            CROSS_COMPILE=true
            TARGET="x86_64-unknown-linux-gnu"
            shift
            ;;
        --cross-arm64)
            CROSS_COMPILE=true
            CROSS_ARM64=true
            TARGET="aarch64-unknown-linux-gnu"
            shift
            ;;
        --appimage)
            CREATE_APPIMAGE=true
            shift
            ;;
        --deb)
            CREATE_DEB=true
            shift
            ;;
        --install-tools)
            INSTALL_TOOLS=true
            shift
            ;;
        --clean)
            CLEAN=true
            shift
            ;;
        --tui-only)
            TUI_ONLY=true
            shift
            ;;
        --dist-dir=*)
            DIST_DIR="${1#*=}"
            shift
            ;;
        --dist-dir)
            DIST_DIR="$2"
            shift 2
            ;;
        --help|-h)
            echo "Usage: $0 [options]"
            echo ""
            echo "Options:"
            echo "  --cross          Cross-compile for Linux x86_64 from macOS"
            echo "  --cross-arm64    Cross-compile for Linux ARM64 from macOS"
            echo "  --appimage       Create AppImage (native Linux only)"
            echo "  --deb            Create .deb package (Debian/Ubuntu)"
            echo "  --install-tools  Download and install linuxdeploy"
            echo "  --clean          Clean build directory before building"
            echo "  --dist-dir=DIR   Output directory (default: <project>/dist, or \$SOTF_DIST_DIR)"
            echo "  --help           Show this help message"
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

# Set build directory based on target and CARGO_TARGET_DIR.
# Release cuts use the `dist` profile (fat LTO + codegen-units=1) — see
# [profile.dist] in root Cargo.toml. Cargo emits to .../dist/ instead of
# .../release/. Cross builds keep the per-triple subdirectory.
TARGET_DIR="${CARGO_TARGET_DIR:-$PROJECT_ROOT/target}"
if $CROSS_COMPILE; then
    BUILD_DIR="$TARGET_DIR/$TARGET/dist"
elif [ -n "${CARGO_BUILD_TARGET:-}" ]; then
    # When CARGO_BUILD_TARGET is set (e.g. inside Docker), binaries go to <target_dir>/<triple>/dist
    TARGET="$CARGO_BUILD_TARGET"
    BUILD_DIR="$TARGET_DIR/$TARGET/dist"
else
    BUILD_DIR="$TARGET_DIR/dist"
fi

# Color output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Download $1 to $2 with resume. Large release assets are truncated on some
# networks (curl 18 / short reads), so each pass appends to any partial file
# (including stale ones from previous failed runs) until the transfer is
# reported complete. --fail matters: without it an HTTP 5xx error page is
# saved as if it were the payload and the pass "succeeds" with a tiny HTML
# file. Returns non-zero after 40 incomplete passes (partial file is kept
# so a later run resumes instead of restarting).
download_with_resume() {
    local url="$1" dest="$2"
    local downloader=""
    if command -v curl &> /dev/null; then
        downloader="curl"
    elif command -v wget &> /dev/null; then
        downloader="wget"
    else
        log_error "Neither curl nor wget found. Please install one of them."
        return 1
    fi

    local pass=1
    local max_passes=40
    while [ "$pass" -le "$max_passes" ]; do
        if [ "$downloader" = "curl" ]; then
            if curl --fail -L -C - --retry 3 --retry-all-errors -o "$dest" "$url"; then
                return 0
            fi
        else
            if wget -c -O "$dest" "$url"; then
                return 0
            fi
        fi
        log_info "Download pass $pass incomplete, resuming..."
        pass=$((pass + 1))
        sleep 5
    done
    return 1
}

# Executability probe for a linuxdeploy AppImage at the given path.
probe_linuxdeploy() {
    if [ -f /.dockerenv ] || [ ! -e /dev/fuse ]; then
        APPIMAGE_EXTRACT_AND_RUN=1 "$1" --list-plugins 2>&1
    else
        "$1" --list-plugins 2>&1
    fi
}

# Download and install linuxdeploy
install_linuxdeploy() {
    log_info "Installing linuxdeploy..."

    # Detect architecture
    local arch
    arch=$(uname -m)
    local tool_url

    case "$arch" in
        x86_64)
            tool_url="https://github.com/linuxdeploy/linuxdeploy/releases/download/${LINUXDEPLOY_VERSION}/linuxdeploy-x86_64.AppImage"
            ;;
        aarch64|arm64)
            tool_url="https://github.com/linuxdeploy/linuxdeploy/releases/download/${LINUXDEPLOY_VERSION}/linuxdeploy-aarch64.AppImage"
            ;;
        *)
            log_error "Unsupported architecture for linuxdeploy: $arch"
            log_info "Please download linuxdeploy manually from:"
            log_info "  https://github.com/linuxdeploy/linuxdeploy/releases"
            exit 1
            ;;
    esac

    mkdir -p "$TOOLS_DIR"

    local tool_path="$TOOLS_DIR/linuxdeploy"

    log_info "Downloading linuxdeploy for $arch..."
    log_info "URL: $tool_url"

    if ! download_with_resume "$tool_url" "$tool_path"; then
        log_error "linuxdeploy download did not complete (partial kept in $tool_path, will resume on retry)"
        exit 1
    fi

    chmod +x "$tool_path"

    if [ ! -f "$tool_path" ] || [ ! -s "$tool_path" ]; then
        log_error "Download failed or file is empty"
        exit 1
    fi

    # Verify the download by running it: a truncated AppImage fails here
    # instead of later at package time. Same FUSE-less handling as
    # run_linuxdeploy below. The file is removed on failure so a later run
    # retries cleanly instead of reusing a corrupt download.
    local plugins
    if ! plugins=$(probe_linuxdeploy "$tool_path"); then
        # Under qemu-user binfmt emulation (foreign-arch Docker build), the
        # kernel's binfmt_misc mask for qemu requires zero padding in ELF
        # e_ident bytes 8..15, but type-2 AppImages store their "AI\002"
        # magic there, so exec fails with "Exec format error" before qemu
        # ever starts. Zeroing those three bytes makes the ELF header match
        # the binfmt magic; the AppImage runtime locates its squashfs via
        # the ELF headers and runs fine with APPIMAGE_EXTRACT_AND_RUN, which
        # is the only mode used in the FUSE-less case. On native hosts the
        # first probe succeeds and the file is left untouched.
        if [ -f /.dockerenv ] || [ ! -e /dev/fuse ]; then
            log_info "linuxdeploy did not execute; clearing AppImage magic bytes for qemu binfmt and retrying..."
            printf '\000\000\000' | dd of="$tool_path" bs=1 seek=8 count=3 conv=notrunc 2>/dev/null
        fi
        if ! plugins=$(probe_linuxdeploy "$tool_path"); then
            log_error "Downloaded linuxdeploy is not functional (truncated download?)"
            rm -f "$tool_path"
            exit 1
        fi
    fi
    log_info "linuxdeploy plugins: $plugins"

    log_success "linuxdeploy installed to $tool_path"
}

run_linuxdeploy() {
    # NO_STRIP: keep symbols like the .deb binaries. Stripping also
    # defeats scripts/check-linux-artifact.sh, which attributes
    # AVX-512 to CPUID-dispatched code by symbol name.
    if [ -f /.dockerenv ] || [ ! -e /dev/fuse ]; then
        NO_STRIP=1 APPIMAGE_EXTRACT_AND_RUN=1 "$LINUXDEPLOY_BIN" "$@"
    else
        NO_STRIP=1 "$LINUXDEPLOY_BIN" "$@"
    fi
}

# Check prerequisites
check_prerequisites() {
    log_info "Checking prerequisites..."

    if ! command -v cargo &> /dev/null; then
        log_error "Rust/Cargo is not installed"
        exit 1
    fi

    if $CROSS_COMPILE; then
        if ! command -v cross &> /dev/null; then
            log_error "cross is not installed. Install with: cargo install cross"
            exit 1
        fi
    fi

    if $CREATE_APPIMAGE; then
        if $CROSS_COMPILE; then
            log_error "AppImage creation is only supported for native Linux builds"
            exit 1
        fi
        # Check for linuxdeploy in PATH or in tools directory, auto-download if missing
        if command -v linuxdeploy &> /dev/null; then
            LINUXDEPLOY_BIN="linuxdeploy"
        elif [ -x "$TOOLS_DIR/linuxdeploy" ]; then
            LINUXDEPLOY_BIN="$TOOLS_DIR/linuxdeploy"
            log_info "Using linuxdeploy from $TOOLS_DIR"
        else
            log_info "linuxdeploy not found, downloading automatically..."
            install_linuxdeploy
            LINUXDEPLOY_BIN="$TOOLS_DIR/linuxdeploy"
        fi
    fi

    if $CREATE_DEB; then
        if ! command -v dpkg-deb &> /dev/null; then
            log_warning "dpkg-deb not found. Will skip .deb creation."
            log_info "Install with: sudo apt install dpkg"
            CREATE_DEB=false
        fi
        if ! command -v fakeroot &> /dev/null; then
            log_warning "fakeroot not found (recommended for .deb creation)"
            log_info "Install with: sudo apt install fakeroot"
        fi
    fi

    log_success "Prerequisites check passed"
}

# Clean build artifacts
clean_build() {
    if $CLEAN; then
        log_info "Cleaning build directory..."
        cargo clean -p "$PACKAGE_NAME"
    fi
}

# Build the binary
build_binary() {
    log_info "Building release binary..."

    cd "$PROJECT_ROOT"

    # Keep C/C++ build scripts (cc-rs / cmake) within the portable x86-64-v2
    # CPU baseline on x86_64 Linux so host AVX/AVX2/SSE4a instructions never
    # leak into shipped binaries.
    local effective_arch="${TARGET:-$(uname -m)}"
    if [[ "$effective_arch" == x86_64* ]]; then
        export CFLAGS="${CFLAGS:-} -march=x86-64-v2 -mtune=generic"
        export CXXFLAGS="${CXXFLAGS:-} -march=x86-64-v2 -mtune=generic"
    fi

    local gpui_features="${SOTF_GPUI_FEATURES_LINUX:-report-export-bundled,gpu-2d,gpu-3d,iamf,streaming,hls,tidal,spotify,mimalloc-allocator,pipewire-io}"
    local tui_features="${SOTF_TUI_FEATURES_LINUX:-iamf,streaming,hls,tidal,spotify,pipewire-io}"
    # Alpine musl TUI-only builds do not install libpipewire headers.
    if [[ "$effective_arch" == *musl* ]]; then
        tui_features="${SOTF_TUI_FEATURES_PORTABLE:-iamf,streaming,hls,tidal,spotify}"
    fi

    # onnx disabled by default in Linux containers where ort prebuilt binaries
    # require glibc 2.38+ (__isoc23_strtol). Set SOTF_LINUX_ENABLE_ONNX=1 on
    # glibc >= 2.38 hosts to opt in.
    if [ "${SOTF_LINUX_ENABLE_ONNX:-0}" = "1" ]; then
        gpui_features="${gpui_features},onnx"
        tui_features="${tui_features},onnx"
    fi

    if ! $TUI_ONLY; then
        sotf_prepare_report_assets "$PROJECT_ROOT" || exit 1
        if $CROSS_COMPILE; then
            log_info "Cross-compiling for $TARGET..."
            CROSS_CONFIG=./builds/CrossFromMacARM.toml cross build --profile dist --package "$PACKAGE_NAME" --no-default-features --features "$gpui_features" --target "$TARGET"
            CROSS_CONFIG=./builds/CrossFromMacARM.toml sotf_build_external_plugin_worker "$PROJECT_ROOT/../sotf-daw" "$TARGET_DIR" "$TARGET" cross
        else
            log_info "Building native Linux binary..."
            cargo build --profile dist --package "$PACKAGE_NAME" --no-default-features --features "$gpui_features"
            sotf_build_external_plugin_worker "$PROJECT_ROOT/../sotf-daw" "$TARGET_DIR" "${CARGO_BUILD_TARGET:-}" cargo
        fi

        if [ ! -f "$BUILD_DIR/$BINARY_NAME" ]; then
            log_error "Binary not found at $BUILD_DIR/$BINARY_NAME"
            exit 1
        fi
        if [ ! -f "$BUILD_DIR/$WORKER_BINARY_NAME" ]; then
            log_error "External plugin worker not found at $BUILD_DIR/$WORKER_BINARY_NAME"
            exit 1
        fi

        log_success "GPUI and external plugin worker binaries built successfully"
    else
        log_info "Skipping GPUI binary (--tui-only mode)"
    fi

    # Build TUI binary
    log_info "Building TUI binary..."
    if $CROSS_COMPILE; then
        CROSS_CONFIG=./builds/CrossFromMacARM.toml cross build --profile dist --no-default-features --features "$tui_features" --package "$TUI_PACKAGE_NAME" --target "$TARGET"
    else
        cargo build --profile dist --no-default-features --features "$tui_features" --package "$TUI_PACKAGE_NAME"
    fi

    if [ ! -f "$BUILD_DIR/$TUI_BINARY_NAME" ]; then
        log_error "TUI binary not found at $BUILD_DIR/$TUI_BINARY_NAME"
        exit 1
    fi

    log_success "TUI binary built successfully"
}

# Create distribution tarball
create_tarball() {
    log_info "Creating distribution tarball..."

    local arch
    if $CROSS_ARM64; then
        arch="arm64"
    elif $CROSS_COMPILE; then
        arch="x86_64"
    else
        # Native build - detect architecture
        case "$(uname -m)" in
            x86_64)
                arch="x86_64"
                ;;
            aarch64|arm64)
                arch="arm64"
                ;;
            *)
                arch="$(uname -m)"
                ;;
        esac
    fi

    local tarball_name="${APP_NAME}-${VERSION}-linux-${arch}"
    local staging_dir="$DIST_DIR/$tarball_name"

    mkdir -p "$DIST_DIR"
    rm -rf "$staging_dir"
    mkdir -p "$staging_dir"

    # Copy binaries
    if ! $TUI_ONLY && [ -f "$BUILD_DIR/$BINARY_NAME" ]; then
        cp "$BUILD_DIR/$BINARY_NAME" "$staging_dir/"
        chmod +x "$staging_dir/$BINARY_NAME"
    fi
    if ! $TUI_ONLY && [ -f "$BUILD_DIR/$WORKER_BINARY_NAME" ]; then
        cp "$BUILD_DIR/$WORKER_BINARY_NAME" "$staging_dir/"
        chmod +x "$staging_dir/$WORKER_BINARY_NAME"
    fi
    cp "$BUILD_DIR/$TUI_BINARY_NAME" "$staging_dir/"
    chmod +x "$staging_dir/$TUI_BINARY_NAME"

    # Copy app assets. Demo audio was moved to data_tests/audio and is
    # distributed separately as sotf-demo.zip via builds/cross.just.
    if [ -d "$PROJECT_ROOT/crates/app-gpui/assets" ]; then
        cp -r "$PROJECT_ROOT/crates/app-gpui/assets" "$staging_dir/"
        rm -rf "$staging_dir/assets/demo-audio"
        find "$staging_dir/assets" -name '.DS_Store' -delete 2>/dev/null || true
        find "$staging_dir/assets" -name '*.sketch' -delete 2>/dev/null || true
    fi

    # Keep the license texts available in the packaged installation layout,
    # independently of the app's copied font assets.
    stage_linux_third_party_notices "$staging_dir/share/doc/sotf"

    # Include desktop integration files
    cp "$ASSETS_DIR/org.spinorama.sotf.desktop" "$staging_dir/"
    if [ -f "$ASSETS_DIR/sotf.png" ]; then
        cp "$ASSETS_DIR/sotf.png" "$staging_dir/org.spinorama.sotf.png"
    fi

    # Create install script for desktop integration
    cat > "$staging_dir/install-desktop.sh" << 'INSTALL_EOF'
#!/bin/sh
# Install sotf-desktop desktop integration (icon + .desktop file)
# Run as: ./install-desktop.sh [--uninstall]
set -e

PREFIX="${XDG_DATA_HOME:-$HOME/.local/share}"
BIN_DIR="$HOME/.local/bin"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

if [ "$1" = "--uninstall" ]; then
    rm -f "$PREFIX/applications/org.spinorama.sotf.desktop"
    rm -f "$PREFIX/icons/hicolor/256x256/apps/org.spinorama.sotf.png"
    rm -f "$BIN_DIR/sotf-desktop"
    rm -f "$BIN_DIR/sotf-external-plugin-worker"
    rm -f "$BIN_DIR/sotf-tui"
    echo "sotf-desktop integration removed."
    exit 0
fi

mkdir -p "$PREFIX/applications"
mkdir -p "$PREFIX/icons/hicolor/256x256/apps"
mkdir -p "$BIN_DIR"

# Install binaries
cp "$SCRIPT_DIR/sotf-desktop" "$BIN_DIR/sotf-desktop"
chmod +x "$BIN_DIR/sotf-desktop"
if [ -f "$SCRIPT_DIR/sotf-external-plugin-worker" ]; then
    cp "$SCRIPT_DIR/sotf-external-plugin-worker" "$BIN_DIR/sotf-external-plugin-worker"
    chmod +x "$BIN_DIR/sotf-external-plugin-worker"
fi
if [ -f "$SCRIPT_DIR/sotf-tui" ]; then
    cp "$SCRIPT_DIR/sotf-tui" "$BIN_DIR/sotf-tui"
    chmod +x "$BIN_DIR/sotf-tui"
fi

# Install desktop file — patch Exec to use the absolute installed path
sed "s|Exec=sotf-desktop|Exec=$BIN_DIR/sotf-desktop|" "$SCRIPT_DIR/org.spinorama.sotf.desktop" \
    > "$PREFIX/applications/org.spinorama.sotf.desktop"

# Install icon
if [ -f "$SCRIPT_DIR/org.spinorama.sotf.png" ]; then
    cp "$SCRIPT_DIR/org.spinorama.sotf.png" "$PREFIX/icons/hicolor/256x256/apps/org.spinorama.sotf.png"
fi

# Update caches
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$PREFIX/icons/hicolor" 2>/dev/null || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$PREFIX/applications" 2>/dev/null || true
fi

echo "sotf-desktop installed to $BIN_DIR/sotf-desktop"
echo "Desktop integration installed. You may need to log out and back in for the icon to appear."
INSTALL_EOF
    chmod +x "$staging_dir/install-desktop.sh"

    # Create a simple README
    cat > "$staging_dir/README.txt" << EOF
sotf-desktop v${VERSION}
========================

A high-quality audio player with advanced EQ and upmixing capabilities.

Running
-------
./sotf-desktop

Desktop Integration (KDE/GNOME)
--------------------------------
Run the install script to integrate with your desktop environment:

    ./install-desktop.sh

This installs the binary, icon, and .desktop file so sotf-desktop appears in
your application menu and taskbar with proper icon and name.

To uninstall:
    ./install-desktop.sh --uninstall

Requirements
------------
- Linux x86_64 or ARM64
- X11 or Wayland display server
- ALSA or PulseAudio for audio output

For more information, visit: https://github.com/pierreaubert/sotf
EOF

    # Create tarball
    cd "$DIST_DIR"
    tar -czvf "${tarball_name}.tar.gz" "$tarball_name"
    rm -rf "$staging_dir"

    log_success "Tarball created: $DIST_DIR/${tarball_name}.tar.gz"
}

# Cache the AppImage type2 runtime in $TOOLS_DIR and export it for
# linuxdeploy's appimage plugin (LDAI_RUNTIME_FILE). appimagetool otherwise
# downloads the runtime from GitHub on every run with no retry, so a
# transient GitHub 5xx fails the whole packaging step at the very end.
# Best-effort: if the download fails here, appimagetool still gets its own
# attempt, exactly as before.
ensure_appimage_runtime() {
    local runtime_arch
    case "$(uname -m)" in
        x86_64)        runtime_arch="x86_64" ;;
        aarch64|arm64) runtime_arch="aarch64" ;;
        *)             return 0 ;;
    esac
    local runtime_path="$TOOLS_DIR/runtime-${runtime_arch}"
    if [ ! -s "$runtime_path" ]; then
        mkdir -p "$TOOLS_DIR"
        log_info "Downloading AppImage runtime (${runtime_arch})..."
        if ! download_with_resume \
            "https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-${runtime_arch}" \
            "$runtime_path"; then
            log_warning "Could not cache AppImage runtime; appimagetool will try downloading it itself"
            rm -f "$runtime_path"
            return 0
        fi
        chmod +x "$runtime_path"
    fi
    export LDAI_RUNTIME_FILE="$runtime_path"
    log_info "Using AppImage runtime: $runtime_path"
}

# Create AppImage (native Linux only)
create_appimage() {
    if ! $CREATE_APPIMAGE; then
        return
    fi

    if $TUI_ONLY; then
        log_info "Skipping AppImage (--tui-only mode, no GPUI binary)"
        return
    fi

    log_info "Creating AppImage..."
    ensure_appimage_runtime

    local appdir="$DIST_DIR/${APP_NAME}.AppDir"
    rm -rf "$appdir"

    # Use the canonical desktop file from builds/linux/
    local desktop_file="$ASSETS_DIR/org.spinorama.sotf.desktop"
    if [ ! -f "$desktop_file" ]; then
        log_error "Desktop file not found: $desktop_file"
        exit 1
    fi

    # Prepare icon — use org.spinorama.sotf name to match app_id and desktop file
    local icon_file=""
    if [ -f "$ASSETS_DIR/sotf.png" ]; then
        local resized_icon="$DIST_DIR/org.spinorama.sotf.png"
        if command -v convert &> /dev/null; then
            convert "$ASSETS_DIR/sotf.png" -resize 256x256 "$resized_icon"
            icon_file="$resized_icon"
        elif command -v ffmpeg &> /dev/null; then
            ffmpeg -y -i "$ASSETS_DIR/sotf.png" -vf scale=256:256 "$resized_icon" 2>/dev/null
            icon_file="$resized_icon"
        else
            # Use the dist icon as-is
            cp "$ASSETS_DIR/sotf.png" "$resized_icon"
            icon_file="$resized_icon"
        fi
    elif [ -f "$PROJECT_ROOT/crates/app-gpui/assets/sotf.png" ]; then
        local resized_icon="$DIST_DIR/org.spinorama.sotf.png"
        if command -v convert &> /dev/null; then
            convert "$PROJECT_ROOT/crates/app-gpui/assets/sotf.png" -resize 256x256 "$resized_icon"
            icon_file="$resized_icon"
        elif command -v ffmpeg &> /dev/null; then
            ffmpeg -y -i "$PROJECT_ROOT/crates/app-gpui/assets/sotf.png" -vf scale=256:256 "$resized_icon" 2>/dev/null
            icon_file="$resized_icon"
        else
            log_warning "No image resizer found (convert/ffmpeg), skipping icon"
        fi
    fi

    # Build AppImage with linuxdeploy.
    # Normalize arch label to match the rest of the dist artifacts (arm64/x86_64,
    # not aarch64).
    local arch
    case "$(uname -m)" in
        aarch64|arm64) arch="arm64" ;;
        x86_64)        arch="x86_64" ;;
        *)             arch="$(uname -m)" ;;
    esac
    export OUTPUT="$DIST_DIR/${APP_NAME}-${VERSION}-linux-${arch}.AppImage"

    # Keep host audio libraries: bundling ALSA/PipeWire would break host
    # plugin/config resolution. The AppImage therefore requires the host
    # libasound and libpipewire client libraries (Ubuntu 24.04 floor
    # ships both; no PipeWire server is required to start).
    local deploy_args=(
        --appdir "$appdir"
        --executable "$BUILD_DIR/$BINARY_NAME"
        --desktop-file "$desktop_file"
        --exclude-library "libasound.so*"
        --exclude-library "libpipewire-0.3.so*"
        --exclude-library "libspa-*.so*"
        --output appimage
    )

    if [ -n "$icon_file" ]; then
        deploy_args+=(--icon-file "$icon_file")
    fi

    run_linuxdeploy "${deploy_args[@]}"

    # Add TUI and isolated external plugin worker binaries (linuxdeploy only
    # handles one primary executable, so stage helper binaries into usr/bin/).
    cp "$BUILD_DIR/$TUI_BINARY_NAME" "$appdir/usr/bin/"
    chmod +x "$appdir/usr/bin/$TUI_BINARY_NAME"
    if [ -f "$BUILD_DIR/$WORKER_BINARY_NAME" ]; then
        cp "$BUILD_DIR/$WORKER_BINARY_NAME" "$appdir/usr/bin/"
        chmod +x "$appdir/usr/bin/$WORKER_BINARY_NAME"
    fi

    # linuxdeploy's second pass writes the final AppImage; stage notices after
    # its initial AppDir population so they are present in that final image.
    stage_linux_third_party_notices "$appdir/usr/share/doc/sotf"

    # Rebuild AppImage with both binaries
    run_linuxdeploy "${deploy_args[@]}"

    rm -rf "$appdir"
    # Don't delete the canonical desktop file — it's a repo asset, not a temp file
    log_success "AppImage created: $OUTPUT"
}

# Create .deb package (Debian/Ubuntu)
create_deb() {
    if ! $CREATE_DEB; then
        return
    fi

    log_info "Creating .deb package..."

    # Determine architecture
    local arch
    local deb_arch
    if $CROSS_ARM64; then
        arch="arm64"
        deb_arch="arm64"
    else
        arch=$(uname -m)
        case "$arch" in
            x86_64)
                deb_arch="amd64"
                ;;
            aarch64)
                deb_arch="arm64"
                ;;
            armv7l)
                deb_arch="armhf"
                ;;
            i686)
                deb_arch="i386"
                ;;
            *)
                deb_arch="$arch"
                ;;
        esac
    fi

    local deb_name="sotf-desktop_${VERSION}_${deb_arch}"
    local deb_dir="$DIST_DIR/${deb_name}"

    rm -rf "$deb_dir"
    mkdir -p "$deb_dir/DEBIAN"
    mkdir -p "$deb_dir/usr/bin"
    mkdir -p "$deb_dir/usr/share/applications"
    mkdir -p "$deb_dir/usr/share/icons/hicolor/256x256/apps"
    mkdir -p "$deb_dir/usr/share/metainfo"
    mkdir -p "$deb_dir/usr/share/doc/sotf"

    # Copy binaries
    cp "$BUILD_DIR/$BINARY_NAME" "$deb_dir/usr/bin/sotf-desktop"
    chmod 755 "$deb_dir/usr/bin/sotf-desktop"
    if [ -f "$BUILD_DIR/$WORKER_BINARY_NAME" ]; then
        cp "$BUILD_DIR/$WORKER_BINARY_NAME" "$deb_dir/usr/bin/$WORKER_BINARY_NAME"
        chmod 755 "$deb_dir/usr/bin/$WORKER_BINARY_NAME"
    fi
    cp "$BUILD_DIR/$TUI_BINARY_NAME" "$deb_dir/usr/bin/$TUI_BINARY_NAME"
    chmod 755 "$deb_dir/usr/bin/$TUI_BINARY_NAME"

    # Install desktop file — filename must match app_id for WM integration.
    # The .desktop already ships with `Exec=sotf-desktop`, so just copy it.
    cp "$ASSETS_DIR/org.spinorama.sotf.desktop" \
        "$deb_dir/usr/share/applications/org.spinorama.sotf.desktop"

    # Install icon — name must match Icon= field in desktop file
    if [ -f "$ASSETS_DIR/sotf.png" ]; then
        cp "$ASSETS_DIR/sotf.png" "$deb_dir/usr/share/icons/hicolor/256x256/apps/org.spinorama.sotf.png"
    elif [ -f "$PROJECT_ROOT/crates/app-gpui/assets/sotf.png" ]; then
        if command -v convert &> /dev/null; then
            convert "$PROJECT_ROOT/crates/app-gpui/assets/sotf.png" -resize 256x256 "$deb_dir/usr/share/icons/hicolor/256x256/apps/org.spinorama.sotf.png"
        else
            cp "$PROJECT_ROOT/crates/app-gpui/assets/sotf.png" "$deb_dir/usr/share/icons/hicolor/256x256/apps/org.spinorama.sotf.png"
        fi
    fi

    # Create copyright file
    cat > "$deb_dir/usr/share/doc/sotf/copyright" << EOF
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: SotF
Source: https://github.com/pierreaubert/sotf

Files: *
Copyright: $(date +%Y) SotF Authors
License: GPL-3.0-or-later
 On Debian systems, the complete text of the GNU General Public License
 version 3 can be found in "/usr/share/common-licenses/GPL-3".
EOF

    # Create changelog (minimal)
    cat > "$deb_dir/usr/share/doc/sotf/changelog" << EOF
sotf (${VERSION}) stable; urgency=medium

  * Release ${VERSION}

 -- SotF Team <sotf@example.com>  $(date -R)
EOF
    gzip -9 -n "$deb_dir/usr/share/doc/sotf/changelog"

    # Calculate installed size (in KB)
    local installed_size
    installed_size=$(du -sk "$deb_dir" | cut -f1)

    # Create control file
    cat > "$deb_dir/DEBIAN/control" << EOF
Package: sotf
Version: ${VERSION}
Section: sound
Priority: optional
Architecture: ${deb_arch}
Installed-Size: ${installed_size}
Depends: libasound2t64 | libasound2 (>= 1.0.16), libgtk-3-0t64 | libgtk-3-0 (>= 3.0), libglib2.0-0t64 | libglib2.0-0 (>= 2.12.0), libpipewire-0.3-0
Recommends: pulseaudio | pipewire-pulse
Maintainer: SotF Team <sotf@example.com>
Homepage: https://github.com/pierreaubert/sotf
Description: High-quality audio player with advanced EQ and upmixing
 SotF (Sound of the Future) is a comprehensive audio player with:
  - Advanced parametric EQ optimization
  - Stereo to 5.0 surround upmixing
  - Support for FLAC, MP3, AAC, OGG, WAV formats
  - Real-time spectrum analysis
  - EBU R128 loudness measurement
EOF

    # Create postinst script to update icon cache
    cat > "$deb_dir/DEBIAN/postinst" << 'EOF'
#!/bin/sh
set -e

if [ "$1" = "configure" ]; then
    # Update icon cache
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -f -t /usr/share/icons/hicolor || true
    fi
    # Update desktop database
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database /usr/share/applications || true
    fi
fi

exit 0
EOF
    chmod 755 "$deb_dir/DEBIAN/postinst"

    # Create postrm script
    cat > "$deb_dir/DEBIAN/postrm" << 'EOF'
#!/bin/sh
set -e

if [ "$1" = "remove" ] || [ "$1" = "purge" ]; then
    # Update icon cache
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -f -t /usr/share/icons/hicolor || true
    fi
    # Update desktop database
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database /usr/share/applications || true
    fi
fi

exit 0
EOF
    chmod 755 "$deb_dir/DEBIAN/postrm"

    # Build the .deb package
    local deb_file="$DIST_DIR/${deb_name}.deb"

    if command -v fakeroot &> /dev/null; then
        fakeroot dpkg-deb --build "$deb_dir" "$deb_file"
    else
        dpkg-deb --build "$deb_dir" "$deb_file"
    fi

    # Clean up
    rm -rf "$deb_dir"

    # Verify the package
    if command -v lintian &> /dev/null; then
        log_info "Running lintian checks..."
        lintian "$deb_file" || true
    fi

    log_success ".deb package created: $deb_file"
}

# Main build process
main() {
    # Handle --install-tools first (standalone operation)
    if $INSTALL_TOOLS; then
        log_info "=========================================="
        log_info "Installing AppImage Tools"
        log_info "=========================================="
        install_linuxdeploy
        log_success "Tools installation complete!"
        exit 0
    fi

    validate_linux_third_party_notice_sources

    log_info "=========================================="
    log_info "Building $APP_NAME v$VERSION for Linux"
    log_info "=========================================="

    check_prerequisites
    clean_build
    build_binary
    create_tarball

    if $CREATE_APPIMAGE; then
        create_appimage
    fi

    if $CREATE_DEB; then
        create_deb
    fi

    log_info "=========================================="
    log_success "Build complete!"
    log_info "=========================================="

    local arch
    local deb_arch
    if $CROSS_ARM64; then
        arch="arm64"
        deb_arch="arm64"
    elif $CROSS_COMPILE; then
        arch="x86_64"
        deb_arch="amd64"
    else
        # Native build - detect architecture
        case "$(uname -m)" in
            x86_64)
                arch="x86_64"
                deb_arch="amd64"
                ;;
            aarch64|arm64)
                arch="arm64"
                deb_arch="arm64"
                ;;
            *)
                arch="$(uname -m)"
                deb_arch="$(uname -m)"
                ;;
        esac
    fi

    local tarball_name="${APP_NAME}-${VERSION}-linux-${arch}"
    if [ -f "$DIST_DIR/${tarball_name}.tar.gz" ]; then
        log_info "Tarball: $DIST_DIR/${tarball_name}.tar.gz"
        log_info "Size: $(du -h "$DIST_DIR/${tarball_name}.tar.gz" | cut -f1)"
    fi

    if $CREATE_APPIMAGE && [ -f "$DIST_DIR/${APP_NAME}-${VERSION}-linux-${arch}.AppImage" ]; then
        log_info "AppImage: $DIST_DIR/${APP_NAME}-${VERSION}-linux-${arch}.AppImage"
    fi

    local deb_file="$DIST_DIR/sotf-desktop_${VERSION}_${deb_arch}.deb"
    if $CREATE_DEB && [ -f "$deb_file" ]; then
        log_info ".deb: $deb_file"
        log_info "Size: $(du -h "$deb_file" | cut -f1)"
        log_info ""
        log_info "Install with: sudo dpkg -i $deb_file"
    fi
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
    main "$@"
fi
