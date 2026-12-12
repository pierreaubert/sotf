#!/usr/bin/env bash
# Shared helpers for SOTF build / release scripts.
# Source this file from a script in scripts/ to avoid duplicating common
# boilerplate.

# Print the absolute path to the project root.
# Uses the script that sourced this library as the anchor.
sotf_project_root() {
    local caller_script="${BASH_SOURCE[1]}"
    local script_dir
    script_dir="$(cd "$(dirname "$caller_script")" && pwd)"
    echo "$(cd "$script_dir/.." && pwd)"
}

# Extract the workspace version from the root Cargo.toml.
# Optional argument: path to project root (defaults to sotf_project_root).
sotf_version() {
    local root="${1:-$(sotf_project_root)}"
    grep -m1 '^version = ' "$root/Cargo.toml" | sed -E 's/version = "(.*)"/\1/'
}

# Print the path of the DejaVu license bundled with the gpui-d3rs package.
# gpui-d3rs is a git dependency (see Cargo.toml/Cargo.lock), so resolve it
# from the cargo checkout of the pinned revision via `cargo metadata` —
# never from a sibling gpui-toolkit checkout on disk, which may not exist
# or may hold a different revision than the build actually uses.
# Argument: path to project root (defaults to sotf_project_root).
sotf_gpui_d3rs_license() {
    local root="${1:-$(sotf_project_root)}"
    local host_triple=""
    host_triple="$(rustc -vV 2>/dev/null | awk '/^host:/ { print $2 }')"
    local meta_args=(--manifest-path "$root/Cargo.toml" --format-version 1)
    if [ -n "$host_triple" ]; then
        meta_args+=(--filter-platform "$host_triple")
    fi
    cargo metadata "${meta_args[@]}" 2>/dev/null \
        | python3 -c '
import json, os, sys
try:
    metadata = json.load(sys.stdin)
except Exception:
    sys.exit(1)
for package in metadata.get("packages", []):
    if package.get("name") == "gpui-d3rs":
        print(os.path.join(
            os.path.dirname(package["manifest_path"]),
            "assets", "DejaVu-LICENSE"))
        break
else:
    sys.exit(1)
'
}

# Color codes
SOTF_RED='\033[0;31m'
SOTF_GREEN='\033[0;32m'
SOTF_YELLOW='\033[1;33m'
SOTF_BLUE='\033[0;34m'
SOTF_CYAN='\033[0;36m'
SOTF_BOLD='\033[1m'
SOTF_NC='\033[0m'

sotf_log_info()    { echo -e "${SOTF_BLUE}[INFO]${SOTF_NC} $1"; }
sotf_log_success() { echo -e "${SOTF_GREEN}[OK]${SOTF_NC} $1"; }
sotf_log_warning() { echo -e "${SOTF_YELLOW}[WARN]${SOTF_NC} $1"; }
sotf_log_error()   { echo -e "${SOTF_RED}[ERROR]${SOTF_NC} $1"; }

sotf_prepare_report_assets() {
    local autoeq_dir="$1/../autoeq"
    local report_dist="$autoeq_dir/crates/autoeq-report-wasm/dist"
    if [ -s "$report_dist/report2d.wasm" ] && [ -s "$report_dist/report2d.js" ]; then
        return 0
    fi
    just --working-directory "$autoeq_dir" --justfile "$autoeq_dir/Justfile" report-dist || return 1
    if [ ! -s "$report_dist/report2d.wasm" ] || [ ! -s "$report_dist/report2d.js" ]; then
        sotf_log_error "AutoEQ report-dist did not produce report2d.wasm and report2d.js"
        return 1
    fi
}

# Canonical shipping feature sets across desktop release scripts.
# Linux omits `report-webview` (webkit2gtk/wry) so portable AppImage/Docker
# containers without WebKit2GTK headers build with full streaming/IAMF/3D support.
export SOTF_GPUI_FEATURES_MACOS_ARM64="shipping,hal,onnx"
export SOTF_GPUI_FEATURES_MACOS_X86="shipping,hal"
export SOTF_GPUI_FEATURES_LINUX="report-export-bundled,gpu-2d,gpu-3d,iamf,streaming,hls,tidal,spotify,mimalloc-allocator,pipewire-io"
export SOTF_GPUI_FEATURES_WINDOWS="shipping"
export SOTF_TUI_FEATURES_PORTABLE="iamf,streaming,hls,tidal,spotify"
export SOTF_TUI_FEATURES_LINUX="iamf,streaming,hls,tidal,spotify,pipewire-io"

# Build the out-of-process external plugin worker (and Windows AppContainer
# launcher when targeting Windows) from the sibling sotf-daw workspace.
sotf_build_external_plugin_worker() {
    local daw_root="$1"
    local target_dir="$2"
    local target="${3:-}"
    local cargo_cmd="${4:-cargo}"
    local -a args=(
        build --profile dist
        --manifest-path "$daw_root/Cargo.toml"
        --target-dir "$target_dir"
        -p sotf-host
        --bin sotf-external-plugin-worker
    )
    if [[ "$target" == *windows* ]]; then
        args+=(--bin sotf-windows-sandbox-launcher)
    fi
    if [ -n "$target" ]; then
        args+=(--target "$target")
    fi
    "$cargo_cmd" "${args[@]}"
}
