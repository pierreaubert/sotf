//! Background library scanner for non-blocking UI updates

use crate::library::{MusicLibrary, is_supported_audio_extension};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use walkdir::WalkDir;

const PROGRESS_UPDATE_TRACK_INTERVAL: usize = 50;
const PROGRESS_UPDATE_TIME_INTERVAL: Duration = Duration::from_secs(1);

/// Throttles progress messages so the UI is updated periodically without
/// allocating on every decoded file.
struct ProgressThrottler {
    last_track_count: AtomicUsize,
    last_progress_at: Mutex<Instant>,
}

impl ProgressThrottler {
    fn new() -> Self {
        Self {
            last_track_count: AtomicUsize::new(0),
            last_progress_at: Mutex::new(Instant::now()),
        }
    }

    /// Returns `true` if enough progress has elapsed to warrant a new message.
    fn should_update(&self, tracks: usize) -> bool {
        let last = self.last_track_count.load(Ordering::Relaxed);
        if tracks >= last + PROGRESS_UPDATE_TRACK_INTERVAL {
            self.last_track_count.store(tracks, Ordering::Relaxed);
            *self.last_progress_at.lock().unwrap() = Instant::now();
            return true;
        }

        let now = Instant::now();
        let mut last_at = self.last_progress_at.lock().unwrap();
        if now.duration_since(*last_at) >= PROGRESS_UPDATE_TIME_INTERVAL {
            *last_at = now;
            true
        } else {
            false
        }
    }
}

/// Message sent by the library scanner thread
#[derive(Debug, Clone)]
pub enum LibraryScanMessage {
    /// Progress update during scanning
    Progress {
        tracks: usize,
        albums: usize,
        total_files: usize,
        phase: &'static str,
    },
    /// Scanning completed successfully
    Complete { tracks: usize, albums: usize },
    /// Scanning failed
    Error { message: String },
}

fn count_supported_audio_files(directories: &[PathBuf], cancellation_token: &AtomicBool) -> usize {
    let mut total = 0;
    for directory in directories {
        for entry in WalkDir::new(directory).follow_links(true) {
            if cancellation_token.load(Ordering::Relaxed) {
                return total;
            }
            let Ok(entry) = entry else {
                continue;
            };
            if entry.file_type().is_file()
                && entry
                    .path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(is_supported_audio_extension)
            {
                total += 1;
            }
        }
    }
    total
}

/// Background library scanner
pub struct LibraryScanner {
    _worker: JoinHandle<()>,
    message_rx: Arc<Mutex<Receiver<LibraryScanMessage>>>,
    cancellation_token: Arc<AtomicBool>,
    pause_flag: Option<Arc<AtomicBool>>,
}

impl std::fmt::Debug for LibraryScanner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LibraryScanner")
            .field("_worker", &"JoinHandle<()>")
            .field("message_rx", &"Arc<Mutex<Receiver<LibraryScanMessage>>>")
            .field("cancellation_token", &self.cancellation_token)
            .field("pause_flag", &self.pause_flag)
            .finish()
    }
}

impl LibraryScanner {
    /// Start a new background library scan (incremental - only new/modified files)
    ///
    /// The scan runs in a background thread and sends progress updates via messages.
    /// The scan results are saved to the database, so after completion the caller
    /// should reload the library from the database.
    #[must_use]
    pub fn start(directories: Vec<PathBuf>) -> Self {
        Self::start_with_options(directories, false, None)
    }

    /// Start with a pause flag that suspends scanning during playback
    pub fn start_with_pause(directories: Vec<PathBuf>, pause_flag: Arc<AtomicBool>) -> Self {
        Self::start_with_options(directories, false, Some(pause_flag))
    }

    /// Start a new background library scan with force option
    ///
    /// If `force` is true, all files will be rescanned regardless of modification time.
    /// `ReplayGain` values are preserved in the database (not overwritten).
    #[must_use]
    pub fn start_force(directories: Vec<PathBuf>) -> Self {
        Self::start_with_options(directories, true, None)
    }

    /// Start a force scan with a pause flag
    pub fn start_force_with_pause(directories: Vec<PathBuf>, pause_flag: Arc<AtomicBool>) -> Self {
        Self::start_with_options(directories, true, Some(pause_flag))
    }

    /// Start a new background library scan with options
    fn start_with_options(
        directories: Vec<PathBuf>,
        force: bool,
        pause_flag: Option<Arc<AtomicBool>>,
    ) -> Self {
        let (message_tx, message_rx) = mpsc::channel::<LibraryScanMessage>();
        let cancellation_token = Arc::new(AtomicBool::new(false));
        let cancellation_token_clone = std::sync::Arc::clone(&cancellation_token);

        let pause_flag_clone = pause_flag.clone();

        let worker = thread::spawn(move || {
            if force {
                log::info!("[LibraryScanner] Starting FORCE background scan (all files)");
            } else {
                log::info!("[LibraryScanner] Starting incremental background scan");
            }

            // Create a new library with database for scanning before counting
            // so incremental rescans of an already-indexed library can avoid a
            // redundant full WalkDir pass over network/NAS shares.
            let mut library = match MusicLibrary::with_database() {
                Ok(lib) => lib,
                Err(e) => {
                    log::error!("[LibraryScanner] Failed to create library: {e}");
                    let _ = message_tx.send(LibraryScanMessage::Error {
                        message: format!("Failed to create library: {e}"),
                    });
                    return;
                }
            };

            let cached_track_count = if force {
                0
            } else {
                library.known_local_track_count()
            };
            let total_files = if cached_track_count > 0 {
                cached_track_count
            } else {
                let _ = message_tx.send(LibraryScanMessage::Progress {
                    tracks: 0,
                    albums: 0,
                    total_files: 0,
                    phase: "Counting files",
                });
                count_supported_audio_files(&directories, &cancellation_token_clone)
            };
            let _ = message_tx.send(LibraryScanMessage::Progress {
                tracks: 0,
                albums: 0,
                total_files,
                phase: "Scanning metadata",
            });

            // Add directories to scan
            for dir in directories {
                if let Err(e) = library.add_directory(dir.clone()) {
                    log::warn!(
                        "[LibraryScanner] Failed to add directory {}: {}",
                        dir.display(),
                        e
                    );
                }
            }

            // Track progress
            let message_tx_clone = message_tx.clone();
            let throttler = Arc::new(ProgressThrottler::new());
            let scan_token = std::sync::Arc::clone(&cancellation_token_clone);

            // Run the scan with progress callback and pause support
            // Use incremental=true (skip unchanged files) unless force is set
            let result = library.scan_incremental_with_progress_and_pause(
                !force,
                Some(scan_token),
                pause_flag_clone,
                &mut move |tracks, albums| {
                    // Keep the footer scan strip responsive without sending
                    // a message for every decoded file in very large
                    // libraries.
                    if throttler.should_update(tracks) {
                        let _ = message_tx_clone.send(LibraryScanMessage::Progress {
                            tracks,
                            albums,
                            total_files: total_files.max(tracks),
                            phase: "Scanning metadata",
                        });
                    }
                },
            );

            match result {
                Ok(()) => {
                    let track_count: usize = library.albums.iter().map(|a| a.tracks.len()).sum();
                    let album_count = library.albums.len();

                    log::info!(
                        "[LibraryScanner] Scan complete: {track_count} tracks in {album_count} albums"
                    );

                    let _ = message_tx.send(LibraryScanMessage::Complete {
                        tracks: track_count,
                        albums: album_count,
                    });
                }
                Err(e) => {
                    log::error!("[LibraryScanner] Scan failed: {e}");
                    let _ = message_tx.send(LibraryScanMessage::Error {
                        message: format!("Scan failed: {e}"),
                    });
                }
            }
        });

        Self {
            _worker: worker,
            message_rx: Arc::new(Mutex::new(message_rx)),
            cancellation_token,
            pause_flag,
        }
    }

    /// Cancel the ongoing scan
    pub fn cancel(&self) {
        log::info!("[LibraryScanner] Cancelling scan...");
        self.cancellation_token.store(true, Ordering::Relaxed);
    }

    /// Try to receive a message without blocking
    #[must_use]
    pub fn try_recv(&self) -> Option<LibraryScanMessage> {
        self.message_rx.lock().ok()?.try_recv().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_throttler_updates_every_track_interval() {
        let throttler = ProgressThrottler::new();

        assert!(
            !throttler.should_update(0),
            "initial zero-track call should not fire until interval or time elapses"
        );
        assert!(!throttler.should_update(1));
        assert!(!throttler.should_update(PROGRESS_UPDATE_TRACK_INTERVAL - 1));
        assert!(
            throttler.should_update(PROGRESS_UPDATE_TRACK_INTERVAL),
            "exactly one interval past the last count should fire"
        );
        assert!(!throttler.should_update(PROGRESS_UPDATE_TRACK_INTERVAL + 1));
        assert!(
            throttler.should_update(PROGRESS_UPDATE_TRACK_INTERVAL * 2),
            "two intervals past the last count should fire"
        );
    }

    #[test]
    fn progress_throttler_updates_on_time_interval() {
        let throttler = ProgressThrottler::new();
        assert!(!throttler.should_update(0));

        // Simulate a long delay without enough new tracks.
        *throttler.last_progress_at.lock().unwrap() =
            Instant::now() - PROGRESS_UPDATE_TIME_INTERVAL - Duration::from_millis(10);

        assert!(
            throttler.should_update(1),
            "time-based update should fire even with fewer than 5 new tracks"
        );
    }
}
