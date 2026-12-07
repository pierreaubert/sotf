#!/usr/bin/env bash
#
# Build script for SotF Android APK and Play Store AAB bundles.
#
# Usage:
#   ./scripts/build-android.sh                         # Release APK (arm64-v8a)
#   ./scripts/build-android.sh --debug                 # Debug APK (arm64-v8a)
#   ./scripts/build-android.sh --aab                   # Release APK + Play Store AAB
#   ./scripts/build-android.sh --abis arm64-v8a,x86_64 # Multi-ABI package
#   ./scripts/build-android.sh --clean                 # Clean Gradle outputs before build
#
# Optional release signing environment variables:
#   ANDROID_KEYSTORE_FILE
#   ANDROID_KEYSTORE_PASSWORD
#   ANDROID_KEY_ALIAS
#   ANDROID_KEY_PASSWORD

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

# shellcheck source=lib/common.sh
source "$SCRIPT_DIR/lib/common.sh"

VERSION="$(sotf_version "$PROJECT_ROOT")"
if [ -z "$VERSION" ]; then
    sotf_log_error "Could not extract version from Cargo.toml"
    exit 1
fi

MODE="release"
BUILD_AAB=false
CLEAN=false
ABIS="${SOTF_ANDROID_ABIS:-arm64-v8a}"
DIST_DIR="${SOTF_DIST_DIR:-$PROJECT_ROOT/dist}"

while [[ $# -gt 0 ]]; do
    case "$1" in
        --release)
            MODE="release"
            shift
            ;;
        --debug)
            MODE="debug"
            shift
            ;;
        --aab|--bundle)
            BUILD_AAB=true
            shift
            ;;
        --abis)
            ABIS="$2"
            shift 2
            ;;
        --abis=*)
            ABIS="${1#*=}"
            shift
            ;;
        --dist-dir)
            DIST_DIR="$2"
            shift 2
            ;;
        --dist-dir=*)
            DIST_DIR="${1#*=}"
            shift
            ;;
        --clean)
            CLEAN=true
            shift
            ;;
        --help|-h)
            sed -n '2,17p' "$0" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            sotf_log_error "Unknown option: $1"
            exit 1
            ;;
    esac
done

ANDROID_GRADLE_DIR="$PROJECT_ROOT/crates/app-android/android/gradle"
if [ ! -d "$ANDROID_GRADLE_DIR" ]; then
    sotf_log_error "Android Gradle directory not found: $ANDROID_GRADLE_DIR"
    exit 1
fi

# Verify prerequisites
if ! command -v cargo >/dev/null 2>&1; then
    sotf_log_error "cargo not found in PATH"
    exit 1
fi
if ! cargo ndk --version >/dev/null 2>&1; then
    sotf_log_error "cargo-ndk is required (install with: cargo install cargo-ndk)"
    exit 1
fi

# Ensure Rust Android targets are installed for every requested ABI.
IFS=',' read -r -a ABI_LIST <<< "$ABIS"
for abi in "${ABI_LIST[@]}"; do
    case "$abi" in
        arm64-v8a)   rust_target="aarch64-linux-android" ;;
        x86_64)      rust_target="x86_64-linux-android" ;;
        armeabi-v7a) rust_target="armv7-linux-androideabi" ;;
        x86)         rust_target="i686-linux-android" ;;
        *)
            sotf_log_error "Unsupported Android ABI: $abi"
            exit 1
            ;;
    esac
    rustup target add "$rust_target" 2>/dev/null || true
done

if [ -x "$ANDROID_GRADLE_DIR/gradlew" ]; then
    GRADLE_CMD=("$ANDROID_GRADLE_DIR/gradlew")
elif command -v gradle >/dev/null 2>&1; then
    GRADLE_CMD=("gradle")
else
    sotf_log_error "Neither gradlew nor gradle found in PATH"
    exit 1
fi

VARIANT_CAP="$(tr '[:lower:]' '[:upper:]' <<< "${MODE:0:1}")${MODE:1}"
GRADLE_TASKS=()
if $CLEAN; then
    GRADLE_TASKS+=("clean")
fi
GRADLE_TASKS+=(":app:assemble${VARIANT_CAP}")
if $BUILD_AAB; then
    GRADLE_TASKS+=(":app:bundle${VARIANT_CAP}")
fi

sotf_log_info "Building SotF Android v${VERSION} (mode=${MODE}, abis=${ABIS})..."
(
    cd "$ANDROID_GRADLE_DIR"
    SOTF_ANDROID_ABIS="$ABIS" "${GRADLE_CMD[@]}" "-PsotfAbis=${ABIS}" "${GRADLE_TASKS[@]}"
)

mkdir -p "$DIST_DIR"
ABI_SLUG="${ABIS//,/+}"

APK_DIR="$ANDROID_GRADLE_DIR/app/build/outputs/apk/$MODE"
APK_SRC="$(find "$APK_DIR" -maxdepth 2 -name '*.apk' 2>/dev/null | sort | head -n 1 || true)"
if [ -z "$APK_SRC" ] || [ ! -f "$APK_SRC" ]; then
    sotf_log_error "Expected Android APK not found under $APK_DIR"
    exit 1
fi
APK_OUT="$DIST_DIR/sotf-${VERSION}-android-${ABI_SLUG}-${MODE}.apk"
cp "$APK_SRC" "$APK_OUT"
sotf_log_success "APK staged: $APK_OUT"

if $BUILD_AAB; then
    AAB_DIR="$ANDROID_GRADLE_DIR/app/build/outputs/bundle/$MODE"
    AAB_SRC="$(find "$AAB_DIR" -maxdepth 2 -name '*.aab' 2>/dev/null | sort | head -n 1 || true)"
    if [ -z "$AAB_SRC" ] || [ ! -f "$AAB_SRC" ]; then
        sotf_log_error "Expected Android App Bundle (.aab) not found under $AAB_DIR"
        exit 1
    fi
    AAB_OUT="$DIST_DIR/sotf-${VERSION}-android-${ABI_SLUG}-${MODE}.aab"
    cp "$AAB_SRC" "$AAB_OUT"
    sotf_log_success "AAB staged: $AAB_OUT"
fi
