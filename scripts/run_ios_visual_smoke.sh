#!/usr/bin/env bash
# Capture a real iOS or tvOS simulator visual smoke screenshot for SotFPlayer.
set -euo pipefail

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "Apple simulator visual smoke tests must run directly on macOS" >&2
    exit 1
fi
if [[ $# -lt 4 || $# -gt 5 ]]; then
    echo "usage: $0 <ios|tvos> <app-path> <bundle-id> <screenshot.png> [device-udid]" >&2
    exit 2
fi

platform="$1"
app_path="$2"
bundle_id="$3"
screenshot="$4"
requested_udid="${5:-}"

if [[ "$platform" != "ios" && "$platform" != "tvos" ]]; then
    echo "platform must be ios or tvos" >&2
    exit 2
fi
if [[ ! -d "$app_path" ]]; then
    echo "simulator app bundle is missing: $app_path" >&2
    exit 1
fi

device_record="$(python3 - "$platform" "$requested_udid" <<'PY'
import json
import subprocess
import sys

platform, requested = sys.argv[1:]
payload = json.loads(subprocess.check_output(
    ["xcrun", "simctl", "list", "devices", "available", "-j"], text=True
))
needle = ".iOS-" if platform == "ios" else ".tvOS-"
candidates = []
for runtime, devices in payload["devices"].items():
    if needle not in runtime:
        continue
    for device in devices:
        if requested and device["udid"] != requested:
            continue
        candidates.append((runtime, device))
if not candidates:
    qualifier = f" with UDID {requested}" if requested else ""
    raise SystemExit(f"no available {platform} simulator{qualifier}")
runtime, device = candidates[-1]
print("|".join((device["udid"], device["name"], device["state"])))
PY
)"
IFS='|' read -r device_udid device_name original_state <<<"$device_record"

booted_by_script=false
launched=false
cleanup() {
    if [[ "$launched" == true ]]; then
        xcrun simctl terminate "$device_udid" "$bundle_id" >/dev/null 2>&1 || true
    fi
    if [[ "$booted_by_script" == true ]]; then
        xcrun simctl shutdown "$device_udid" >/dev/null 2>&1 || true
    fi
}
trap cleanup EXIT

if [[ "$original_state" != "Booted" ]]; then
    xcrun simctl boot "$device_udid"
    booted_by_script=true
fi
xcrun simctl bootstatus "$device_udid" -b
xcrun simctl install "$device_udid" "$app_path"
xcrun simctl launch "$device_udid" "$bundle_id" >/dev/null
launched=true
sleep 2

mkdir -p "$(dirname "$screenshot")"
xcrun simctl io "$device_udid" screenshot "$screenshot"
echo "Captured $platform simulator screenshot ($device_name) -> $screenshot"
