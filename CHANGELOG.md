# Changelog

## [Unreleased]

## 0.8.0

### Changed

- Unified every member crate in the `sotf` workspace to inherit `[workspace.package]` version `0.8.0` (`version.workspace = true`).
- Updated internal acoustic and DSP dependencies to `math-{dsp,iir-fir,rir} 0.7`, `autoeq`/`roomeq` `0.6`, `sofa-reader 0.3`, and `sotf-capture 0.7`.
- Updated `sotf-player` and `app-gpui` RoomEQ configuration, verification, and report window integration for the Forum Acusticum 2026 / ECMA-418-2 reporting and optimization schema updates.
- Refined `app-gpui` UI geometry, action rows, icon assets, and design-token checks with dedicated geometry tests (`ui_geometry_tests.rs`).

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

