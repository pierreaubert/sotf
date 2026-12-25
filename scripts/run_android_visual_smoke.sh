#!/usr/bin/env bash
# Capture a real Android emulator/device visual smoke screenshot + accessibility dump for SOTF.
set -euo pipefail

if [[ $# -lt 3 || $# -gt 4 ]]; then
    echo "usage: $0 <apk> <screenshot.png> <accessibility.xml> [serial]" >&2
    exit 2
fi

apk="$1"
screenshot="$2"
accessibility="$3"
requested_serial="${4:-}"
package="org.spinorama.sotf"
activity=".SotfActivity"
adb="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-/opt/homebrew/share/android-commandlinetools}}/platform-tools/adb"

if [[ ! -f "$apk" ]]; then
    echo "Android APK is missing: $apk" >&2
    exit 1
fi
if [[ ! -x "$adb" ]]; then
    echo "adb is missing or not executable: $adb" >&2
    exit 1
fi

if [[ -n "$requested_serial" ]]; then
    serial="$requested_serial"
else
    device_list="$("$adb" devices | awk 'NR > 1 && $2 == "device" { print $1 }')"
    device_count="$(awk 'NF { count++ } END { print count + 0 }' <<<"$device_list")"
    if [[ "$device_count" -ne 1 ]]; then
        echo "expected exactly one connected Android device; pass an explicit serial" >&2
        exit 1
    fi
    serial="$device_list"
fi

cleanup() {
    "$adb" -s "$serial" shell am force-stop "$package" >/dev/null 2>&1 || true
}
trap cleanup EXIT

"$adb" -s "$serial" install -r "$apk" >/dev/null
"$adb" -s "$serial" shell am force-stop "$package"
"$adb" -s "$serial" shell am start -W "$package/$activity" >/dev/null
sleep 2

mkdir -p "$(dirname "$screenshot")" "$(dirname "$accessibility")"
"$adb" -s "$serial" exec-out screencap -p >"$screenshot"
"$adb" -s "$serial" shell uiautomator dump /sdcard/sotf-accessibility.xml >/dev/null
"$adb" -s "$serial" shell uiautomator dump /sdcard/sotf-accessibility.xml >/dev/null
"$adb" -s "$serial" exec-out cat /sdcard/sotf-accessibility.xml >"$accessibility"
echo "Captured Android visual smoke ($serial) -> $screenshot"
