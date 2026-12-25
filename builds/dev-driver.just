# Dev-driver scenario suites.

dev_driver_gpui_features := "qa, onnx, hal, gpu-2d, gpu-3d, iamf, dev-api, streaming, hls"

# Build the GPUI binary used by GPUI suite TOMLs.
[group('dev-driver')]
dev-driver-build-gpui:
	cargo build -p sotf-gpui --bin sotf-desktop --features "{{dev_driver_gpui_features}}"

# Build the TUI binary used by the TUI suite TOML.
[group('dev-driver')]
dev-driver-build-tui:
	cargo build -p sotf-tui --features dev-api --bin sotf-tui

# Run one scenario against an already-running app with dev-api enabled.
[group('dev-driver')]
dev-driver-scenario scenario url='http://127.0.0.1:7777':
	cargo run -p sotf-dev-driver -- {{scenario}} --url {{url}} -v

# Run the GPUI smoke suite.
[group('dev-driver')]
dev-driver-smoke: dev-driver-build-gpui
	cargo run -p sotf-dev-driver -- run-suite crates/sotf-dev-driver/suites/smoke.toml -v

# Run the full GPUI screen/action matrix.
[group('dev-driver')]
dev-driver-full: dev-driver-build-gpui
	cargo run -p sotf-dev-driver -- run-suite crates/sotf-dev-driver/suites/full_matrix.toml -v

# Run the RoomEQ wizard matrix.
[group('dev-driver')]
dev-driver-roomeq: dev-driver-build-gpui
	cargo run -p sotf-dev-driver -- run-suite crates/sotf-dev-driver/suites/roomeq_matrix.toml -v

# Run the two-process remote-server suite (headless fixture server + GPUI client).
[group('dev-driver')]
dev-driver-remote-server: dev-driver-build-gpui
	cargo run -p sotf-dev-driver -- run-suite crates/sotf-dev-driver/suites/remote_server.toml -v

# Run all TUI scenarios.
[group('dev-driver')]
dev-driver-tui: dev-driver-build-tui
	cargo run -p sotf-dev-driver -- run-suite crates/sotf-dev-driver/suites/tui.toml -v

# Run every checked-in suite. This is intentionally long-running.
[group('dev-driver')]
dev-driver-all: dev-driver-smoke dev-driver-full dev-driver-roomeq dev-driver-tui
    @echo "All sotf-dev-driver suites passed."

# Build the off-screen Metal visual review binary (macOS).
[group('dev-driver')]
visual-review-build:
	cargo build -p sotf-gpui --features visual-qa --bin plugin_visual_review

# Capture seeded desktop visual review screenshots across core screens.
[group('dev-driver')]
visual-review-desktop out='target/qa-gpui/visual-review/desktop': visual-review-build
	#!/usr/bin/env bash
	set -euo pipefail
	for surface in home library now-playing queue studio rack room-eq headphone-eq preferences spectrum; do
	  for vp in 1280x800 1600x1000 2560x1440; do
	    target/debug/plugin_visual_review --output "{{out}}/$vp/$surface" --surface "$surface" --plugin EQ --platform desktop --design macos --seeded --viewport "$vp"
	  done
	done

# Capture seeded mobile visual review screenshots for iOS (Apple HIG), Android (Material 3), and iPad.
[group('dev-driver')]
visual-review-mobile out='target/qa-gpui/visual-review/mobile': visual-review-build
	#!/usr/bin/env bash
	set -euo pipefail
	for surface in home library now-playing queue studio rack room-eq headphone-eq preferences spectrum; do
	  target/debug/plugin_visual_review --output "{{out}}/ios-390x844/$surface" --surface "$surface" --plugin EQ --platform phone --design apple-hig --seeded --viewport 390x844
	  target/debug/plugin_visual_review --output "{{out}}/android-360x800/$surface" --surface "$surface" --plugin EQ --platform phone --design material3 --seeded --viewport 360x800
	  target/debug/plugin_visual_review --output "{{out}}/ipad-820x1180/$surface" --surface "$surface" --plugin EQ --platform tablet --design apple-hig --seeded --viewport 820x1180
	done

# Capture both desktop and mobile seeded visual review suites.
[group('dev-driver')]
visual-review-all: visual-review-desktop visual-review-mobile
	@echo "Desktop and mobile visual review captures completed."

# Build and run the state-aware desktop all-app fuzzer.
[group('dev-driver')]
dev-driver-fuzz target='desktop-gpui' seed='1' steps='1000':
    #!/usr/bin/env bash
    set -euo pipefail
    case "{{target}}" in
      desktop-gpui) just dev-driver-build-gpui ;;
      tui) just dev-driver-build-tui ;;
      player-cli) cargo build -p app-cli --bin player-cli ;;
      recorder-cli) cargo build -p app-cli --bin sotf-recorder-cli ;;
      headless-server) just dev-driver-build-gpui ;;
      systemwide-daemon) cargo build --manifest-path ../sotf-systemwide/Cargo.toml -p sotf-daemon --bin sotf-daemon ;;
      *) ;;
    esac
    cargo run -p sotf-dev-driver -- fuzz --target "{{target}}" --seed "{{seed}}" --steps "{{steps}}"
