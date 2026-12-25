# Changelog

## [Unreleased]

## 0.8.0

### Added

- `plugin_visual_review`: added `--platform desktop|tablet|phone`, `--design <preset>`, and `--seeded` demo library/queue/playback fixtures so desktop, iOS (Apple HIG), Android (Material 3), and iPad layouts share one deterministic off-screen visual review harness, plus `just visual-review-desktop`, `just visual-review-mobile`, and `just visual-review-all` recipes.
- Added Tier-3 simulator/emulator visual smoke scripts (`scripts/run_ios_visual_smoke.sh` and `scripts/run_android_visual_smoke.sh`).

### Changed

- Unified every member crate in the `sotf` workspace to inherit `[workspace.package]` version `0.8.0` (`version.workspace = true`).
- Updated `gpui-toolkit` to `0.12.2` (`28b97cd8`), `plugins-gpui` to `0.5.5`, and internal acoustic/DSP dependencies to `math-{dsp,iir-fir,rir} 0.7`, `autoeq`/`roomeq` `0.6`, `sofa-reader 0.3`, and `sotf-capture 0.7`.
- Updated `sotf-player` and `app-gpui` RoomEQ configuration, verification, and report window integration for the Forum Acusticum 2026 / ECMA-418-2 reporting and optimization schema updates.
- Refined `app-gpui` UI geometry, action rows, icon assets, and design-token checks with dedicated geometry tests (`ui_geometry_tests.rs`).
- Updated `app-gpui` design token bridge (`Ds::from_cx`) to consume density-scaled spacing accessors from `gpui-design` 0.12.2 and align `d.control_*` directly with `gpui-ui-kit` `ControlHeights`.
- Collapsed desktop Studio top navigation (`studio-categories` and `studio-subtools`) into a single compact horizontal bar with a hairline separator, and upgraded the desktop Studio Hub into bounded surface cards with icons.
- Collapsed the desktop Library toolbar from three stacked rows into a single responsive wrapping bar, unified Preferences header + left-aligned icon sidebar + content inside a centered `82 rem` shell, and bounded wide-viewport layouts on Now Playing (`68 rem`) and workflow wizards (`72 rem`).
- Sized the desktop EQ frequency-response graph responsively to available vertical height instead of a fixed constant.

### Fixed

- Fixed dark-mode primary accent contrast in `Theme::dark()`, `Theme::midnight()`, and `plugins-gpui` (`PluginTheme::dark()`) with white `text_on_accent`/`icon_on_accent` on WCAG AA >= 4.9:1 primary blue, plus active pill/tab contrast on the phone shell (`render_phone_tab_item`, `render_phone_tool_toggle`, `phone-plugin-sheet-bypass`).
- Added missing accessibility labels on `footer-collapse` and `studio-subtools`, fixed the full-width stretched `Browse library` CTA on empty Queue and stretched `Audio Analysis` disclosure bar + duplicate `Thread Count` label in Preferences Library settings.
- Removed duplicate wizard step dropdowns, duplicate Spectrum headers/toggles, and duplicate EQ parameter labels/steppers inside the phone shell, pinned the empty-state phone Home header at the top with a primary Library CTA, tightened phone Library chip horizontal padding to eliminate right-edge clipping, refreshed library caches in `--seeded` visual captures, and fixed missing icon color on phone tool toggles.
- Removed the overflowing right-hand meter legend in `render_combined_meter` that clipped dB ticks off the right edge of the Studio Rack.

## 0.7.23

### Fixed

- HAL heartbeat: track consumer `read_position` backlog progress instead of producer `write_position`/`frame_counter` in `driver-hal`, preventing a circular deadlock that permanently silenced systemwide audio after any transient >3 s stall or pause.
- Search: prevent single-letter `PlayerView` shortcuts from stealing keystrokes on the first character typed into the Library search bar; show search results on the Genre tab; index both `album_artist` and track `artist` in `library_fts` (schema v25); add fast in-memory substring fallback and typo-tolerant fuzzy matching (e.g. `avolnation` → `AWOLNATION`) in album and track views.
- Security: use constant-time comparison for SOTF API bearer and media tokens.
- Security: block public WAN, DNS, and metadata IPs in DLNA GENA callback URLs.
- Security: bound concurrent MPD server sessions with a semaphore.
- Security: bound Spotify OAuth callback/token reads and ignore non-callback probes.
- Security: stop auto-granting music directories to external plugins; allow adding unprobed plugins.
- Fail fast on unavailable root library directories; match the 4-byte PNG magic when sniffing artwork.
- Quote FTS5 prefix tokens so punctuation and operators in search terms no longer cause syntax errors.
- Avoid local-file gapless prequeue for federated and streaming tracks.
- Skip unreadable entries and broken symlinks during library directory scan; sort multi-disc album tracks by disc number before track number.
- `report_window` now errors on iOS/tvOS field retake instead of silently dropping the value.

### Changed

- Database migrations are transactional and idempotent; future or corrupt databases are rejected.
- Presets, tokens, servers, plugin graphs, and the remaining persistence writes now use atomic writes.
- GPUI config gains a schema version, full validation, and corrupt-file quarantine; the dead TUI config migration is replaced with explicit version validation.
- All git dependencies are rev-pinned at lockfile commits; `gpui-toolkit` is upgraded to `0.12` (rev `5bddab40`, single `gpui` source) and `math-audio` is pinned to rev `73737531`.
- Crate versions aligned across the workspace (`align_crate_versions --apply`); `rust-version = "1.99.0"` declared in `workspace.package` with `multiple_crate_versions` set to warn.
- Library loading batches SQLite track loading/mtimes, caches prepared writes, scopes FTS triggers, and avoids double scan walks; the UI skips redundant FTS fallback, caches sort keys, and throttles non-meter tick redraws.
- Build: enforce apple-m1 and x86-64-v2 CPU baselines across macOS, Linux, and Windows.

### Tests

- Remove the stale nextest exclusion; the tests it pointed at live in sotf-systemwide and the hang is fixed.
- Fix E0063 in the `capture_frontend` test and drop the dead duplicate `capture_session`.

