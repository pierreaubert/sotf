//! Cross-platform OS media controls for SOTF apps.
//!
//! Replaces the [`souvlaki`] crate with a tighter, dependency-light API:
//!
//! - **macOS**: `MPRemoteCommandCenter` + `MPNowPlayingInfoCenter` via the
//!   modern `objc2-media-player` bindings (no `cocoa-rs` chain).
//! - **Linux / FreeBSD**: MPRIS via `mpris-server` (zbus-based, modern).
//! - **Windows / iOS / tvOS / other**: graceful no-op `MediaControls::new`
//!   returns `Err(Error::Unsupported)` so callers fall back without panics.

// FFI wrapper crate: every "unsafe" is a thin pass-through to the Apple
// MediaPlayer / mpris-server APIs whose preconditions are documented at the
// framework level, not per call site. The pedantic lints below produce noise
// that obscures the actual structure rather than catching bugs here.
#![allow(
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    clippy::unnecessary_wraps,
    clippy::items_after_statements,
    clippy::semicolon_outside_block,
    clippy::undocumented_unsafe_blocks,
    clippy::unnecessary_safety_comment,
    clippy::clone_on_ref_ptr,
    reason = "pedantic noise on a thin FFI wrapper crate; see crate docs"
)]

use std::time::Duration;

mod backend;
mod types;

pub use types::{
    MediaControlEvent, MediaMetadata, MediaPlayback, MediaPosition, MprisCapabilities,
    PlatformConfig, SeekDirection, WindowHandle,
};

/// Errors produced by media-control operations.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("media controls are not supported on this platform")]
    Unsupported,
    #[error("failed to initialize media controls: {0}")]
    Init(String),
    #[error("failed to update media controls: {0}")]
    Update(String),
    #[error("failed to attach event handler: {0}")]
    Attach(String),
}

/// Cross-platform OS media-controls handle.
///
/// Dropping the handle joins the backend callback thread, so `Drop` may block
/// briefly (for example while a D-Bus call drains). On macOS the
/// command-center detach is additionally queued on the main queue on a
/// best-effort basis: if the process is tearing down before the queue drains,
/// stale targets may survive until process exit (see
/// `PLATFORM_LIMITATIONS.md`).
pub struct MediaControls {
    inner: backend::Backend,
}

impl std::fmt::Debug for MediaControls {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MediaControls").finish_non_exhaustive()
    }
}

impl MediaControls {
    /// Create a new media-controls handle for the current platform.
    ///
    /// On unsupported platforms (Windows, iOS, tvOS, ...) this returns
    /// [`Error::Unsupported`]; callers should treat that as "no OS media
    /// controls available" rather than a hard failure.
    ///
    /// On macOS, construction wires `MPRemoteCommandCenter` targets and must
    /// happen on the main thread. Later [`Self::set_metadata`] and
    /// [`Self::set_playback`] calls may come from any thread.
    pub fn new(config: PlatformConfig<'_>) -> Result<Self, Error> {
        Ok(Self {
            inner: backend::Backend::new(config)?,
        })
    }

    /// Register an event handler invoked from the OS-controls callback
    /// thread (macOS main run loop / D-Bus reader thread).
    ///
    /// `handler` must be `Send + 'static`. The `'static` bound prevents the
    /// closure from borrowing app or player state; ownership of any captured
    /// state stays with the backend. When `MediaControls` is dropped the
    /// backend joins its handler thread and removes OS-registered targets,
    /// so the closure is dropped before app/player state can disappear.
    /// Use a channel inside the closure if you need the events on a different
    /// thread.
    pub fn attach(
        &mut self,
        handler: impl FnMut(MediaControlEvent) + Send + 'static,
    ) -> Result<(), Error> {
        self.inner.attach(Box::new(handler))
    }

    /// Update the Now-Playing metadata.
    ///
    /// Delivery is fire-and-forget: the call queues the update on the
    /// platform backend and returns `Ok(())` once queued. On macOS the update
    /// is applied asynchronously on the main queue and may be dropped if the
    /// process is tearing down; callers cannot distinguish an applied update
    /// from a dropped one. An `Err` is returned only when the backend itself
    /// is already gone.
    pub fn set_metadata(&mut self, metadata: MediaMetadata<'_>) -> Result<(), Error> {
        self.inner.set_metadata(metadata)
    }

    /// Update the playback state (playing/paused/stopped + optional progress).
    ///
    /// Same fire-and-forget delivery contract as [`Self::set_metadata`].
    /// Calling this before any [`Self::set_metadata`] is safe: the macOS
    /// backend lazily initialises an empty info dictionary so the elapsed
    /// time is still shown.
    pub fn set_playback(&mut self, playback: MediaPlayback) -> Result<(), Error> {
        self.inner.set_playback(playback)
    }
}

/// Convenience helper used by callers that want to construct a `MediaPosition`
/// from a `f64` of seconds without depending on `Duration` directly.
impl MediaPosition {
    /// Build a `MediaPosition` from a `f64` second count.
    ///
    /// `NaN`, infinities, and non-positive values clamp to zero. Positive
    /// finite values larger than a duration can represent clamp to its maximum.
    /// Use this constructor when the value comes from external/untrusted
    /// sources (UI scrubbers, MPRIS, lock-screen `positionTime`, ...).
    #[must_use]
    pub fn from_secs_f64(secs: f64) -> Self {
        if !secs.is_finite() || secs <= 0.0 {
            Self(Duration::ZERO)
        } else {
            Self(Duration::try_from_secs_f64(secs).unwrap_or(Duration::MAX))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_position_from_secs_handles_nan() {
        // `Duration::from_secs_f64(NaN)` panics — the constructor's job
        // is to guard against that.
        let p = MediaPosition::from_secs_f64(f64::NAN);
        assert_eq!(p.0, Duration::ZERO);
    }

    #[test]
    fn media_position_from_secs_handles_infinities() {
        assert_eq!(
            MediaPosition::from_secs_f64(f64::INFINITY).0,
            Duration::ZERO
        );
        assert_eq!(
            MediaPosition::from_secs_f64(f64::NEG_INFINITY).0,
            Duration::ZERO
        );
    }

    #[test]
    fn media_position_from_secs_handles_negative() {
        assert_eq!(MediaPosition::from_secs_f64(-1.0).0, Duration::ZERO);
    }

    #[test]
    fn media_position_from_secs_preserves_positive() {
        let p = MediaPosition::from_secs_f64(1.5);
        assert_eq!(p.0, Duration::from_millis(1500));
    }

    #[test]
    fn media_position_from_secs_clamps_finite_overflow() {
        assert_eq!(MediaPosition::from_secs_f64(f64::MAX).0, Duration::MAX);
    }

    #[test]
    fn media_controls_new_on_unsupported_platform() {
        // On macOS / Linux this test would initialize a real backend, so it
        // only exercises the stub path. The non-macOS/non-Linux CI target
        // therefore covers the public Unsupported return path end-to-end.
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "freebsd")))]
        {
            let cfg = PlatformConfig::default()
                .with_dbus_name("test")
                .with_display_name("Test");
            assert!(matches!(MediaControls::new(cfg), Err(Error::Unsupported)));
        }
    }

    #[test]
    // Only platforms whose backend can be constructed off the main thread:
    // macOS needs the main thread and Windows has no backend (Unsupported).
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    fn media_controls_debug_is_non_exhaustive() {
        // `Debug` must not expose internal backend state. Skipped on macOS
        // because backend construction must happen on the main thread.
        let fmt = format!(
            "{:?}",
            MediaControls {
                inner: backend::Backend::new(
                    PlatformConfig::default()
                        .with_dbus_name("sotf_test")
                        .with_display_name("SOTF Test"),
                )
                .unwrap(),
            }
        );
        assert!(fmt.starts_with("MediaControls"));
        assert!(fmt.contains(".."));
    }
}
